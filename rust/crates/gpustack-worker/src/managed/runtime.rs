//! Offline planning and ownership discovery for Server-managed vLLM workloads.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpustack_client::types::{ModelInstancePublic, ModelPublic};
use gpustack_runtime::docker::ContainerRuntime;
use thiserror::Error;

use crate::accelerator::AcceleratorBackend;
use crate::runner::{ExplicitRunnerResolver, RunnerPlatform, RunnerResolveRequest, RunnerResolver};
use crate::runtime_core::{
    OwnedContainer, RuntimeCoreError, discover_owned_container, resolve_immutable_image,
};
use crate::workload::{
    LABEL_MODEL_INSTANCE_ID, VllmDtype, VllmExtraArg, VllmOptions, WorkloadBuildRequest,
    WorkloadError, WorkloadGpu, WorkloadMode, WorkloadSpecV2,
};

use super::{LocalModelResolver, MANAGED_PORT_END, MANAGED_PORT_START, ResolveError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedGpu {
    pub backend: AcceleratorBackend,
    pub host_index: u32,
    pub uuid: String,
    pub runtime_version: Option<String>,
    pub arch_family: Option<String>,
    pub running_compute_processes: usize,
}

pub struct ManagedWorkloadPlanner {
    #[cfg(target_os = "linux")]
    pub(super) admission: Option<super::file_manager::admission::Admission>,
    worker_id: i64,
    worker_uuid: String,
    worker_ip: IpAddr,
    resolver: LocalModelResolver,
    cache_root: PathBuf,
    container_user: String,
    gpus: Vec<ManagedGpu>,
    runners: Arc<dyn RunnerResolver>,
}

impl ManagedWorkloadPlanner {
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new(
        worker_id: i64,
        worker_uuid: String,
        worker_ip: IpAddr,
        resolver: LocalModelResolver,
        cache_root: PathBuf,
        container_user: String,
        gpus: Vec<ManagedGpu>,
    ) -> Self {
        Self {
            worker_id,
            worker_uuid,
            worker_ip,
            resolver,
            cache_root,
            container_user,
            gpus,
            runners: Arc::new(ExplicitRunnerResolver),
            #[cfg(target_os = "linux")]
            admission: None,
        }
    }

    #[must_use]
    pub fn with_runner_resolver(mut self, runners: Arc<dyn RunnerResolver>) -> Self {
        self.runners = runners;
        self
    }

    pub fn plan(
        &self,
        model: &ModelPublic,
        instance: &ModelInstancePublic,
    ) -> Result<WorkloadSpecV2, ManagedRuntimePlanError> {
        self.plan_for_state(model, instance, true, "starting")
    }

    /// Reconstructs an owned workload after start without treating its own GPU process as drift.
    pub fn plan_existing(
        &self,
        model: &ModelPublic,
        instance: &ModelInstancePublic,
    ) -> Result<WorkloadSpecV2, ManagedRuntimePlanError> {
        self.plan_for_state(model, instance, false, "starting")
    }

    /// Reconstructs a Server-RUNNING workload for startup adoption only.
    pub fn plan_running(
        &self,
        model: &ModelPublic,
        instance: &ModelInstancePublic,
    ) -> Result<WorkloadSpecV2, ManagedRuntimePlanError> {
        self.plan_for_state(model, instance, false, "running")
    }

    /// Reconstructs a failed workload before an authorized restart transition.
    pub fn plan_error(
        &self,
        model: &ModelPublic,
        instance: &ModelInstancePublic,
    ) -> Result<WorkloadSpecV2, ManagedRuntimePlanError> {
        self.plan_for_state(model, instance, false, "error")
    }

    pub(super) fn plan_for_state(
        &self,
        model: &ModelPublic,
        instance: &ModelInstancePublic,
        require_idle_gpu: bool,
        required_state: &'static str,
    ) -> Result<WorkloadSpecV2, ManagedRuntimePlanError> {
        self.validate_model_and_instance(model, instance, required_state)?;
        let resolved_path = instance
            .resolved_path
            .as_deref()
            .ok_or_else(|| contract("STARTING ModelInstance requires a non-empty resolved_path"))?;
        let canonical_path = if instance.source.0 == "model_scope" {
            model
                .validate_model_scope_instance(instance, self.worker_id)
                .map_err(|e| contract(e.to_string()))?;
            // Never run a Server-supplied remote path through the local path resolver.
            #[cfg(target_os = "linux")]
            {
                self.admission
                    .as_ref()
                    .and_then(|a| a.directory(instance))
                    .ok_or_else(|| contract("ModelScope requires a verified published snapshot"))?
            }
            #[cfg(not(target_os = "linux"))]
            return Err(contract("ModelScope runtime requires Linux"));
        } else {
            let resolved = self.resolver.resolve(Path::new(resolved_path))?;
            let canonical_path = fs::canonicalize(resolved_path)
                .map_err(|error| contract(format!("cannot canonicalize resolved_path: {error}")))?;
            if !resolved.paths.iter().any(|path| path == &canonical_path) {
                return Err(contract(
                    "resolved_path is not one of the canonical local model artifacts",
                ));
            }
            canonical_path
        };

        let gpu_indexes = instance
            .gpu_indexes
            .as_deref()
            .ok_or_else(|| contract("Managed workloads require one or two GPU indexes"))?;
        let mut workload_gpus = Vec::with_capacity(gpu_indexes.len());
        let mut accelerator_backend = None;
        for &gpu_index in gpu_indexes {
            let mut matching_gpus = self.gpus.iter().filter(|gpu| gpu.host_index == gpu_index);
            let gpu = matching_gpus.next().ok_or_else(|| {
                contract(format!("GPU index {gpu_index} is absent from inventory"))
            })?;
            if matching_gpus.next().is_some() {
                return Err(contract(format!(
                    "GPU index {gpu_index} is ambiguous across accelerator backends"
                )));
            }
            if require_idle_gpu && gpu.running_compute_processes != 0 {
                return Err(contract(format!(
                    "GPU index {gpu_index} has active compute processes"
                )));
            }
            if accelerator_backend
                .as_ref()
                .is_some_and(|backend| backend != &gpu.backend)
            {
                return Err(contract(
                    "Managed workload cannot combine different accelerator backends",
                ));
            }
            accelerator_backend.get_or_insert_with(|| gpu.backend.clone());
            workload_gpus.push(WorkloadGpu {
                uuid: gpu.uuid.clone(),
                host_index: gpu.host_index,
            });
        }
        let tensor_parallel_size = workload_gpus.len() as u32;
        let accelerator_backend = accelerator_backend
            .ok_or_else(|| contract("Managed workload has no selected accelerator"))?;

        let port = instance
            .port
            .ok_or_else(|| contract("STARTING ModelInstance requires an assigned port"))?;
        if !(MANAGED_PORT_START..=MANAGED_PORT_END).contains(&port)
            || instance.ports.as_deref() != Some(&[port])
        {
            return Err(contract(
                "Managed port and ports must identify one port in 40000-40063",
            ));
        }

        let selected_gpu = workload_gpus
            .first()
            .and_then(|selected| {
                self.gpus.iter().find(|gpu| {
                    gpu.host_index == selected.host_index && gpu.backend == accelerator_backend
                })
            })
            .ok_or_else(|| contract("Managed workload has no selected accelerator"))?;
        let platform = RunnerPlatform::host_linux().map_err(|error| contract(error.to_string()))?;
        let runner = self
            .runners
            .resolve(&RunnerResolveRequest {
                explicit_image: model.image_name.as_deref(),
                accelerator_backend: &accelerator_backend,
                backend_variant: None,
                runtime_version: selected_gpu.runtime_version.as_deref(),
                service: "vllm",
                service_version: None,
                platform,
            })
            .map_err(|error| contract(error.to_string()))?;
        let vllm =
            parse_vllm_parameters(model.backend_parameters.as_deref(), tensor_parallel_size)?;

        WorkloadSpecV2::build(WorkloadBuildRequest {
            mode: WorkloadMode::Managed,
            owner_id: self.worker_uuid.clone(),
            deployment_id: instance.id.to_string(),
            managed_worker_uuid: Some(self.worker_uuid.clone()),
            model_path: canonical_path,
            cache_path: self.cache_root.join(instance.id.to_string()),
            served_model_name: model.name.clone(),
            requested_image: runner.image.clone(),
            resolved_image_digest: runner.image,
            accelerator_backend,
            gpus: workload_gpus,
            service_host: self.worker_ip.to_string(),
            service_port: port,
            tensor_parallel_size,
            container_user: self.container_user.clone(),
            vllm,
            environment: BTreeMap::new(),
        })
        .map_err(Into::into)
    }

    pub async fn discover(
        &self,
        runtime: &dyn ContainerRuntime,
        spec: &WorkloadSpecV2,
    ) -> Result<OwnedContainer, ManagedRuntimePlanError> {
        if spec.mode != WorkloadMode::Managed {
            return Err(contract(
                "Managed discovery requires a Managed workload spec",
            ));
        }
        // The broad instance-only query exposes partially labelled conflicts before mutation.
        let filters = BTreeMap::from([(
            LABEL_MODEL_INSTANCE_ID.to_string(),
            spec.deployment_id.clone(),
        )]);
        discover_owned_container(runtime, &filters, spec)
            .await
            .map_err(Into::into)
    }

    pub async fn verify_local_image(
        &self,
        runtime: &dyn ContainerRuntime,
        spec: &WorkloadSpecV2,
    ) -> Result<(), ManagedRuntimePlanError> {
        let platform = RunnerPlatform::host_linux().map_err(|error| contract(error.to_string()))?;
        resolve_immutable_image(runtime, &spec.requested_image, &platform).await?;
        Ok(())
    }

    fn validate_model_and_instance(
        &self,
        model: &ModelPublic,
        instance: &ModelInstancePublic,
        required_state: &'static str,
    ) -> Result<(), ManagedRuntimePlanError> {
        instance
            .validate_source_for_worker(self.worker_id)
            .map_err(|error| contract(error.to_string()))?;
        if instance.state.0 != required_state {
            return Err(contract(format!(
                "Managed runtime planning requires authoritative {} state",
                required_state.to_ascii_uppercase()
            )));
        }
        if instance.model_id != model.id
            || instance.model_name != model.name
            || model.source != instance.source
            || model.backend.as_deref() != Some("vLLM")
            || model.local_path != instance.local_path
        {
            return Err(contract(
                "Model and ModelInstance runtime inputs do not match",
            ));
        }
        let worker_ip = self.worker_ip.to_string();
        if instance.worker_ip.as_deref() != Some(worker_ip.as_str()) {
            return Err(contract(
                "ModelInstance Worker IP does not match this Worker",
            ));
        }
        if !managed_gpu_indexes_in_scope(instance.gpu_indexes.as_deref()) {
            return Err(contract(
                "Managed workloads require one or two strictly increasing GPU indexes",
            ));
        }
        if model
            .env
            .as_ref()
            .is_some_and(|environment| !environment.is_empty())
        {
            return Err(contract(
                "Managed R1 does not accept Model environment overrides",
            ));
        }
        if instance
            .injected_backend_parameters
            .as_ref()
            .is_some_and(|parameters| !parameters.is_empty())
        {
            return Err(contract(
                "Managed R1 does not accept pre-existing injected backend parameters",
            ));
        }
        Ok(())
    }
}

fn parse_vllm_parameters(
    parameters: Option<&[String]>,
    tensor_parallel_size: u32,
) -> Result<VllmOptions, ManagedRuntimePlanError> {
    let mut options = VllmOptions::default();
    let parameters = flatten_backend_parameters(parameters)?;
    let mut seen_structured = BTreeSet::new();
    let mut index = 0;
    while index < parameters.len() {
        let start = index;
        let (flag, inline_value) = split_parameter_token(&parameters[index])?;
        index += 1;
        let mut values = inline_value.into_iter().collect::<Vec<_>>();
        while index < parameters.len() && !is_parameter_token(&parameters[index]) {
            values.push(parameters[index].as_str());
            index += 1;
        }
        let structured = matches!(
            flag,
            "--tensor-parallel-size"
                | "--max-model-len"
                | "--gpu-memory-utilization"
                | "--dtype"
                | "--trust-remote-code"
                | "--enforce-eager"
                | "--kv-cache-dtype"
                | "--max-num-seqs"
                | "--enable-prefix-caching"
        );
        if structured && !seen_structured.insert(flag.to_string()) {
            return Err(contract(format!("duplicate backend parameter {flag}")));
        }
        match flag {
            "--tensor-parallel-size" => {
                if parse_positive_u32(flag, &values)? != tensor_parallel_size {
                    return Err(contract(
                        "tensor parallel size must equal the assigned GPU count",
                    ));
                }
            }
            "--max-model-len" => {
                options.max_model_len = Some(parse_positive_u32(flag, &values)?);
            }
            "--gpu-memory-utilization" => {
                let value = required_value(flag, &values)?
                    .parse::<f64>()
                    .map_err(|_| contract("GPU memory utilization must be numeric"))?;
                if !value.is_finite() || value <= 0.0 || value > 1.0 {
                    return Err(contract("GPU memory utilization must be in (0, 1]"));
                }
                options.gpu_memory_utilization = Some(value);
            }
            "--dtype" => {
                options.dtype = Some(match required_value(flag, &values)? {
                    "auto" => VllmDtype::Auto,
                    "half" => VllmDtype::Half,
                    "float16" => VllmDtype::Float16,
                    "bfloat16" => VllmDtype::Bfloat16,
                    "float" => VllmDtype::Float,
                    "float32" => VllmDtype::Float32,
                    _ => return Err(contract("unsupported vLLM dtype")),
                });
            }
            "--trust-remote-code" => {
                require_flag(flag, &values)?;
                options.trust_remote_code = true;
            }
            "--enforce-eager" => {
                require_flag(flag, &values)?;
                options.enforce_eager = true;
            }
            "--kv-cache-dtype" => {
                let value = required_value(flag, &values)?;
                if !matches!(value, "auto" | "fp8" | "fp8_e4m3" | "fp8_e5m2" | "fp8_inc") {
                    return Err(contract("unsupported vLLM KV cache dtype"));
                }
                options.extra_args.push(VllmExtraArg {
                    flag: flag.to_string(),
                    value: Some(value.to_string()),
                });
            }
            "--max-num-seqs" => {
                options.extra_args.push(VllmExtraArg {
                    flag: flag.to_string(),
                    value: Some(parse_positive_u32(flag, &values)?.to_string()),
                });
            }
            "--enable-prefix-caching" => {
                require_flag(flag, &values)?;
                options.extra_args.push(VllmExtraArg {
                    flag: flag.to_string(),
                    value: None,
                });
            }
            _ => options
                .extra_argv
                .extend(parameters[start..index].iter().cloned()),
        }
    }
    Ok(options)
}

fn flatten_backend_parameters(
    parameters: Option<&[String]>,
) -> Result<Vec<String>, ManagedRuntimePlanError> {
    let mut tokens = Vec::new();
    for parameter in parameters.unwrap_or_default() {
        if parameter.contains(['\0', '\u{1f}']) {
            return Err(contract(
                "backend parameters contain a forbidden control character",
            ));
        }
        let parameter = parameter.trim();
        if parameter.is_empty() {
            continue;
        }
        let first = parameter.split_whitespace().next().unwrap_or_default();
        if is_parameter_token(first) {
            tokens.extend(split_backend_expression(parameter)?);
        } else {
            tokens.push(parameter.to_string());
        }
    }
    Ok(tokens)
}

fn split_backend_expression(expression: &str) -> Result<Vec<String>, ManagedRuntimePlanError> {
    let (masked, replacements) = mask_inline_json(expression)?;
    let normalized = normalize_backend_continuations(&masked);
    let mut tokens = shlex::split(&normalized)
        .ok_or_else(|| contract("backend parameters contain invalid quoting or escaping"))?;
    for token in &mut tokens {
        for (placeholder, json) in &replacements {
            if token.contains(placeholder) {
                *token = token.replace(placeholder, json);
            }
        }
    }
    Ok(tokens)
}

fn normalize_backend_continuations(expression: &str) -> String {
    let mut normalized = expression.replace("\\\r\n", " ").replace("\\\n", " ");
    let trimmed_len = normalized.trim_end().len();
    let trailing_backslashes = normalized[..trimmed_len]
        .chars()
        .rev()
        .take_while(|character| *character == '\\')
        .count();
    if trailing_backslashes % 2 == 1 {
        normalized.truncate(trimmed_len - 1);
    }
    normalized
}

fn mask_inline_json(
    expression: &str,
) -> Result<(String, Vec<(String, String)>), ManagedRuntimePlanError> {
    let characters = expression.chars().collect::<Vec<_>>();
    let mut masked = String::new();
    let mut replacements = Vec::new();
    let mut index = 0;
    while index < characters.len() {
        if characters[index] == '='
            && characters
                .get(index + 1)
                .is_some_and(|character| matches!(character, '{' | '['))
        {
            let start = index + 1;
            let mut cursor = start;
            let mut depth = 0_u32;
            let mut in_string = false;
            let mut escaped = false;
            while cursor < characters.len() {
                let character = characters[cursor];
                if escaped {
                    escaped = false;
                } else if character == '\\' {
                    escaped = true;
                } else if character == '"' {
                    in_string = !in_string;
                } else if !in_string {
                    if matches!(character, '{' | '[') {
                        depth += 1;
                    } else if matches!(character, '}' | ']') {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            cursor += 1;
                            break;
                        }
                    }
                }
                cursor += 1;
            }
            if depth != 0 || in_string {
                return Err(contract(
                    "backend parameters contain unterminated inline JSON",
                ));
            }
            let json = characters[start..cursor].iter().collect::<String>();
            let placeholder = format!("\u{1f}JSON_{}\u{1f}", replacements.len());
            replacements.push((placeholder.clone(), json));
            masked.push('=');
            masked.push_str(&placeholder);
            index = cursor;
            continue;
        }
        masked.push(characters[index]);
        index += 1;
    }
    Ok((masked, replacements))
}

fn is_parameter_token(token: &str) -> bool {
    let flag = token.split_once('=').map_or(token, |(flag, _)| flag);
    flag.starts_with("--") && flag.len() > 2
}

fn split_parameter_token(token: &str) -> Result<(&str, Option<&str>), ManagedRuntimePlanError> {
    let (flag, value) = token
        .split_once('=')
        .map_or((token, None), |(flag, value)| (flag, Some(value)));
    if !is_parameter_token(flag) || flag.chars().any(char::is_whitespace) {
        return Err(contract(
            "backend parameter values must follow a valid --flag",
        ));
    }
    Ok((flag, value))
}

pub(super) fn managed_gpu_indexes_in_scope(indexes: Option<&[u32]>) -> bool {
    let Some(indexes) = indexes else {
        return false;
    };
    (1..=2).contains(&indexes.len()) && indexes.windows(2).all(|pair| pair[0] < pair[1])
}

fn parse_positive_u32(flag: &str, values: &[&str]) -> Result<u32, ManagedRuntimePlanError> {
    let value = required_value(flag, values)?
        .parse::<u32>()
        .map_err(|_| contract(format!("{flag} must be a positive integer")))?;
    if value == 0 {
        return Err(contract(format!("{flag} must be a positive integer")));
    }
    Ok(value)
}

fn required_value<'a>(flag: &str, values: &[&'a str]) -> Result<&'a str, ManagedRuntimePlanError> {
    match values {
        [value] if !value.is_empty() => Ok(value),
        [] | [""] => Err(contract(format!("{flag} requires a value"))),
        _ => Err(contract(format!("{flag} accepts exactly one value"))),
    }
}

fn require_flag(flag: &str, values: &[&str]) -> Result<(), ManagedRuntimePlanError> {
    if !values.is_empty() {
        return Err(contract(format!("{flag} does not accept a value")));
    }
    Ok(())
}

fn contract(message: impl Into<String>) -> ManagedRuntimePlanError {
    ManagedRuntimePlanError::Contract(message.into())
}

#[derive(Debug, Error)]
pub enum ManagedRuntimePlanError {
    #[error("Managed runtime contract failed: {0}")]
    Contract(String),
    #[error(transparent)]
    Resolve(#[from] ResolveError),
    #[error(transparent)]
    Workload(#[from] WorkloadError),
    #[error(transparent)]
    RuntimeCore(#[from] RuntimeCoreError),
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::Mutex;

    use futures_util::stream;
    use gpustack_client::types::{ModelInstanceState, Paginated};
    use gpustack_runtime::docker::{
        ContainerCreateResult, ContainerDetails, ContainerListEntry, ContainerLogOptions,
        ContainerSpec, ContainerState, DockerDaemonInfo, ImageIdentity, RuntimeError,
        RuntimeFuture, RuntimeLogStream,
    };

    use super::*;
    use crate::accelerator::ContainerInjectorRegistry;
    use crate::managed::store::{MANAGED_MANIFEST_SCHEMA_VERSION, ManagedRuntimeManifest};
    use crate::workload::{LABEL_SPEC_HASH, VllmDtype};

    const IMAGE: &str =
        "runner@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn container_spec(spec: &WorkloadSpecV2) -> ContainerSpec {
        let injection = ContainerInjectorRegistry::nvidia()
            .plan(&spec.accelerator_selections())
            .expect("NVIDIA injection");
        spec.container_spec(&injection).expect("container spec")
    }

    struct Fixture {
        _root: tempfile::TempDir,
        planner: ManagedWorkloadPlanner,
        model: ModelPublic,
        instance: ModelInstancePublic,
    }

    impl Fixture {
        fn new() -> Self {
            let root = tempfile::tempdir().expect("model root");
            let model_path = root.path().join("model");
            fs::create_dir(&model_path).expect("model directory");
            fs::write(model_path.join("config.json"), b"{}").expect("model config");
            let resolver = LocalModelResolver::new();
            let models: Paginated<ModelPublic> = serde_json::from_str(include_str!(
                "../../../../fixtures/server-v2.2.3/models-full-sync.response.json"
            ))
            .expect("model fixture");
            let instances: Paginated<ModelInstancePublic> = serde_json::from_str(include_str!(
                "../../../../fixtures/server-v2.2.3/model-instances-full-sync.response.json"
            ))
            .expect("instance fixture");
            let mut model = models.items.into_iter().next().expect("model");
            model.image_name = Some(IMAGE.to_string());
            model.backend_parameters = Some(vec![
                "--tensor-parallel-size=1".to_string(),
                "--max-model-len=2048".to_string(),
                "--gpu-memory-utilization=0.5".to_string(),
                "--dtype=auto".to_string(),
                "--enforce-eager".to_string(),
            ]);
            model.local_path = Some(model_path.display().to_string());
            let mut instance = instances.items.into_iter().next().expect("instance");
            instance.state = ModelInstanceState("starting".to_string());
            instance.port = Some(MANAGED_PORT_START);
            instance.ports = Some(vec![MANAGED_PORT_START]);
            instance.local_path = model.local_path.clone();
            instance.resolved_path = model.local_path.clone();
            let planner = ManagedWorkloadPlanner::new(
                101,
                "worker-uuid".to_string(),
                "192.0.2.10".parse().expect("worker IP"),
                resolver,
                root.path().join("cache"),
                "1004:1004".to_string(),
                vec![ManagedGpu {
                    backend: AcceleratorBackend::cuda(),
                    host_index: 0,
                    uuid: "GPU-example".to_string(),
                    runtime_version: Some("13.0".to_owned()),
                    arch_family: Some("Ampere".to_owned()),
                    running_compute_processes: 0,
                }],
            );
            Self {
                _root: root,
                planner,
                model,
                instance,
            }
        }

        fn spec(&self) -> WorkloadSpecV2 {
            self.planner
                .plan(&self.model, &self.instance)
                .expect("managed plan")
        }

        fn spec_error(&self) -> String {
            self.planner
                .plan(&self.model, &self.instance)
                .expect_err("Managed plan must fail")
                .to_string()
        }

        fn use_dual_gpu(&mut self) {
            self.instance.gpu_indexes = Some(vec![0, 1]);
            self.instance.gpu_addresses =
                Some(vec!["worker:0".to_string(), "worker:1".to_string()]);
            self.model.backend_parameters = Some(vec![
                "--tensor-parallel-size=2".to_string(),
                "--max-model-len=2048".to_string(),
                "--gpu-memory-utilization=0.5".to_string(),
                "--dtype=auto".to_string(),
                "--enforce-eager".to_string(),
            ]);
            self.planner.gpus.push(ManagedGpu {
                backend: AcceleratorBackend::cuda(),
                host_index: 1,
                uuid: "GPU-second".to_string(),
                runtime_version: Some("13.0".to_owned()),
                arch_family: Some("Ampere".to_owned()),
                running_compute_processes: 0,
            });
        }
    }

    #[derive(Default)]
    struct FakeRuntime {
        image: Option<ImageIdentity>,
        listed: Vec<ContainerListEntry>,
        inspected: BTreeMap<String, ContainerDetails>,
        filters: Mutex<VecDeque<BTreeMap<String, String>>>,
    }

    impl ContainerRuntime for FakeRuntime {
        fn daemon_info(&self) -> RuntimeFuture<'_, DockerDaemonInfo> {
            Box::pin(async { Err(RuntimeError::Client("not used".to_string())) })
        }

        fn inspect_image<'a>(&'a self, _image: &'a str) -> RuntimeFuture<'a, ImageIdentity> {
            Box::pin(async move {
                self.image
                    .clone()
                    .ok_or_else(|| RuntimeError::Client("missing fake image".to_string()))
            })
        }

        fn list_containers<'a>(
            &'a self,
            labels: &'a BTreeMap<String, String>,
        ) -> RuntimeFuture<'a, Vec<ContainerListEntry>> {
            Box::pin(async move {
                self.filters
                    .lock()
                    .expect("filters")
                    .push_back(labels.clone());
                Ok(self.listed.clone())
            })
        }

        fn create_container<'a>(
            &'a self,
            _spec: &'a ContainerSpec,
        ) -> RuntimeFuture<'a, ContainerCreateResult> {
            Box::pin(async { Err(RuntimeError::Client("not used".to_string())) })
        }

        fn start_container<'a>(&'a self, _id: &'a str) -> RuntimeFuture<'a, ()> {
            Box::pin(async { Err(RuntimeError::Client("not used".to_string())) })
        }

        fn inspect_container<'a>(&'a self, id: &'a str) -> RuntimeFuture<'a, ContainerDetails> {
            Box::pin(async move {
                self.inspected
                    .get(id)
                    .cloned()
                    .ok_or(RuntimeError::NotFound {
                        operation: "container inspect",
                    })
            })
        }

        fn stop_container<'a>(&'a self, _id: &'a str, _timeout: u64) -> RuntimeFuture<'a, ()> {
            Box::pin(async { Err(RuntimeError::Client("not used".to_string())) })
        }

        fn remove_container<'a>(&'a self, _id: &'a str, _force: bool) -> RuntimeFuture<'a, ()> {
            Box::pin(async { Err(RuntimeError::Client("not used".to_string())) })
        }

        fn logs<'a>(&'a self, _id: &'a str, _options: ContainerLogOptions) -> RuntimeLogStream<'a> {
            Box::pin(stream::empty())
        }
    }

    fn owned_runtime(spec: &WorkloadSpecV2) -> FakeRuntime {
        let details = ContainerDetails {
            id: "container-1".to_string(),
            name: Some(spec.container_name.clone()),
            image_id: Some(format!("sha256:{}", "a".repeat(64))),
            state: ContainerState::Running,
            exit_code: None,
            error: None,
            oom_killed: false,
            labels: spec.labels.clone(),
        };
        FakeRuntime {
            listed: vec![ContainerListEntry {
                id: details.id.clone(),
                names: vec![spec.container_name.clone()],
                image: Some(spec.requested_image.clone()),
                image_id: details.image_id.clone(),
                state: details.state,
                status: None,
                labels: details.labels.clone(),
            }],
            inspected: BTreeMap::from([(details.id.clone(), details)]),
            ..Default::default()
        }
    }

    #[test]
    fn planner_normalizes_the_frozen_single_gpu_contract() {
        let fixture = Fixture::new();
        let spec = fixture.spec();

        assert_eq!(spec.mode, WorkloadMode::Managed);
        assert_eq!(spec.service_port, MANAGED_PORT_START);
        assert_eq!(spec.gpus[0].uuid, "GPU-example");
        assert_eq!(spec.vllm.max_model_len, Some(2048));
        assert_eq!(spec.vllm.gpu_memory_utilization, Some(0.5));
        assert_eq!(spec.vllm.dtype, Some(VllmDtype::Auto));
        assert!(spec.vllm.enforce_eager);
        assert!(spec.vllm.extra_args.is_empty());
        assert!(spec.vllm.extra_argv.is_empty());
        assert_eq!(
            spec.labels.get(LABEL_MODEL_INSTANCE_ID).map(String::as_str),
            Some("301")
        );
        assert_eq!(spec.spec_hash.len(), 64);
    }

    #[test]
    fn planner_preserves_a_single_dtk_assignment() {
        let mut fixture = Fixture::new();
        fixture.planner.gpus[0].backend = AcceleratorBackend::dtk();
        fixture.planner.gpus[0].uuid = "GPU-hygon-fixture".to_string();
        fixture.planner.gpus[0].runtime_version = Some("26.04".to_string());
        fixture.planner.gpus[0].arch_family = Some("gfx916".to_string());

        let spec = fixture.spec();

        assert_eq!(spec.accelerator_backend, AcceleratorBackend::dtk());
        assert_eq!(spec.schema_version, 3);
        assert_eq!(
            spec.accelerator_selections()[0].backend,
            AcceleratorBackend::dtk()
        );
    }

    #[test]
    fn planner_rejects_mixed_accelerator_backends() {
        let mut fixture = Fixture::new();
        fixture.use_dual_gpu();
        fixture.planner.gpus[1].backend = AcceleratorBackend::dtk();

        assert!(
            fixture
                .spec_error()
                .contains("cannot combine different accelerator backends")
        );
    }

    #[test]
    fn planner_rejects_an_index_shared_by_multiple_accelerator_backends() {
        let mut fixture = Fixture::new();
        let mut dtk = fixture.planner.gpus[0].clone();
        dtk.backend = AcceleratorBackend::dtk();
        dtk.uuid = "GPU-hygon-fixture".to_string();
        fixture.planner.gpus.push(dtk);

        assert!(
            fixture
                .spec_error()
                .contains("ambiguous across accelerator backends")
        );
    }

    #[test]
    fn planner_accepts_common_safe_vllm_cache_and_batching_options() {
        let mut fixture = Fixture::new();
        fixture.model.backend_parameters.as_mut().unwrap().extend([
            "--kv-cache-dtype=fp8".to_string(),
            "--max-num-seqs=1".to_string(),
            "--enable-prefix-caching".to_string(),
        ]);

        let command = fixture.spec().vllm_command();

        assert!(
            command
                .windows(2)
                .any(|pair| pair == ["--kv-cache-dtype", "fp8"])
        );
        assert!(
            command
                .windows(2)
                .any(|pair| pair == ["--max-num-seqs", "1"])
        );
        assert!(command.contains(&"--enable-prefix-caching".to_string()));
    }

    #[test]
    fn planner_accepts_space_separated_structured_parameters() {
        let mut fixture = Fixture::new();
        fixture.model.backend_parameters = Some(vec![
            "--tensor-parallel-size".to_string(),
            "1".to_string(),
            "--max-model-len 2048".to_string(),
            "--gpu-memory-utilization 0.5".to_string(),
            "--dtype auto".to_string(),
            "--trust-remote-code".to_string(),
            "--enforce-eager".to_string(),
        ]);

        let spec = fixture.spec();

        assert_eq!(spec.vllm.max_model_len, Some(2048));
        assert_eq!(spec.vllm.gpu_memory_utilization, Some(0.5));
        assert_eq!(spec.vllm.dtype, Some(VllmDtype::Auto));
        assert!(spec.vllm.trust_remote_code);
        assert!(spec.vllm.enforce_eager);
        assert!(spec.vllm.extra_argv.is_empty());
    }

    #[test]
    fn planner_rejects_invalid_safe_vllm_option_values() {
        let mut invalid_dtype = Fixture::new();
        invalid_dtype
            .model
            .backend_parameters
            .as_mut()
            .unwrap()
            .push("--kv-cache-dtype=unknown".to_string());
        assert!(
            invalid_dtype
                .spec_error()
                .contains("unsupported vLLM KV cache dtype")
        );

        let mut invalid_batch_size = Fixture::new();
        invalid_batch_size
            .model
            .backend_parameters
            .as_mut()
            .unwrap()
            .push("--max-num-seqs=0".to_string());
        assert!(
            invalid_batch_size
                .spec_error()
                .contains("--max-num-seqs must be a positive integer")
        );
    }

    #[test]
    fn planner_maps_the_complete_dual_gpu_assignment_to_tp2() {
        let mut fixture = Fixture::new();
        fixture.use_dual_gpu();

        let spec = fixture.spec();

        assert_eq!(
            spec.gpus,
            [
                WorkloadGpu {
                    host_index: 0,
                    uuid: "GPU-example".to_string(),
                },
                WorkloadGpu {
                    host_index: 1,
                    uuid: "GPU-second".to_string(),
                },
            ]
        );
        assert_eq!(spec.tensor_parallel_size, 2);
        assert_eq!(
            container_spec(&spec).device_requests[0].device_ids,
            ["GPU-example", "GPU-second"]
        );
    }

    #[test]
    fn planner_rejects_noncanonical_assignments_and_tp_mismatch() {
        let mut reversed = Fixture::new();
        reversed.use_dual_gpu();
        reversed.instance.gpu_indexes = Some(vec![1, 0]);
        assert!(reversed.spec_error().contains("strictly increasing"));

        let mut duplicate = Fixture::new();
        duplicate.instance.gpu_indexes = Some(vec![0, 0]);
        assert!(duplicate.spec_error().contains("strictly increasing"));

        let mut mismatch = Fixture::new();
        mismatch.use_dual_gpu();
        mismatch.model.backend_parameters = Some(vec!["--tensor-parallel-size=1".to_string()]);
        assert!(mismatch.spec_error().contains("assigned GPU count"));

        let mut missing = Fixture::new();
        missing.use_dual_gpu();
        missing.planner.gpus.pop();
        assert!(missing.spec_error().contains("absent from inventory"));

        let mut busy = Fixture::new();
        busy.use_dual_gpu();
        busy.planner.gpus[1].running_compute_processes = 1;
        assert!(busy.spec_error().contains("active compute"));
    }

    #[test]
    fn planner_rejects_protected_parameters_and_assignment_drift() {
        let mut fixture = Fixture::new();
        fixture
            .model
            .backend_parameters
            .as_mut()
            .expect("parameters")
            .push("--api-key=secret".to_string());
        assert!(
            fixture
                .planner
                .plan(&fixture.model, &fixture.instance)
                .expect_err("protected flag")
                .to_string()
                .contains("Worker-controlled")
        );

        fixture.model.backend_parameters = Some(vec!["--tensor-parallel-size=1".to_string()]);
        fixture.instance.worker_id = Some(999);
        assert!(
            fixture
                .planner
                .plan(&fixture.model, &fixture.instance)
                .expect_err("assignment drift")
                .to_string()
                .contains("assigned to worker")
        );
    }

    #[test]
    fn planner_passes_through_unknown_parameters_with_python_compatible_shapes() {
        let mut fixture = Fixture::new();
        fixture.model.backend_parameters.as_mut().unwrap().extend([
            "--safetensors-load-strategy prefetch".to_string(),
            "--lora-modules adapter-a adapter-b".to_string(),
            "--disable-log-requests".to_string(),
            "--disable-log-requests".to_string(),
            "--compilation-config={\"level\": 3, \"use_cudagraph\": true}".to_string(),
        ]);

        let spec = fixture.spec();

        assert_eq!(
            spec.vllm.extra_argv,
            [
                "--safetensors-load-strategy",
                "prefetch",
                "--lora-modules",
                "adapter-a",
                "adapter-b",
                "--disable-log-requests",
                "--disable-log-requests",
                "--compilation-config={\"level\": 3, \"use_cudagraph\": true}",
            ]
        );
        assert!(spec.vllm_command().ends_with(&spec.vllm.extra_argv));
    }

    #[test]
    fn pooling_runner_reaches_the_spec_hash_manifest_and_final_command() {
        let mut fixture = Fixture::new();
        let automatic = fixture.spec();
        fixture
            .model
            .backend_parameters
            .as_mut()
            .expect("parameters")
            .push("--runner=pooling".to_string());

        let pooling = fixture.spec();

        assert_eq!(pooling.vllm.extra_argv, ["--runner=pooling"]);
        assert_ne!(pooling.spec_hash, automatic.spec_hash);
        assert_eq!(
            pooling.labels.get(LABEL_SPEC_HASH),
            Some(&pooling.spec_hash)
        );
        assert!(pooling.vllm_command().ends_with(&pooling.vllm.extra_argv));

        let manifest = ManagedRuntimeManifest {
            schema_version: MANAGED_MANIFEST_SCHEMA_VERSION,
            instance_id: fixture.instance.id,
            worker_uuid: "worker-uuid".to_string(),
            spec: pooling,
            container_id: "container-pooling".to_string(),
            restart_count: 0,
            started_at_unix: 10,
            last_observed_state: "starting".to_string(),
        };
        manifest.validate().expect("valid pooling manifest");
        let value = serde_json::to_value(manifest).expect("serialize pooling manifest");
        assert_eq!(
            value["spec"]["vllm"]["extra_argv"],
            serde_json::json!(["--runner=pooling"])
        );
    }

    #[test]
    fn planner_tolerates_a_pasted_trailing_line_continuation() {
        let mut fixture = Fixture::new();
        fixture.model.backend_parameters = Some(vec!["--disable-log-requests \\".to_string()]);

        assert_eq!(fixture.spec().vllm.extra_argv, ["--disable-log-requests"]);
    }

    #[test]
    fn planner_rejects_malformed_or_orphan_backend_parameters() {
        for parameter in [
            "orphan-value",
            "--flag='unterminated",
            "--compilation-config={\"level\": 3",
        ] {
            let mut fixture = Fixture::new();
            fixture.model.backend_parameters = Some(vec![parameter.to_string()]);

            assert!(!fixture.spec_error().is_empty());
        }
    }

    #[test]
    fn planner_accepts_visible_absolute_paths_and_rejects_a_busy_gpu() {
        let mut fixture = Fixture::new();
        let outside = tempfile::tempdir().expect("outside");
        let outside_path = outside.path().display().to_string();
        fixture.instance.resolved_path = Some(outside_path.clone());
        let spec = fixture
            .planner
            .plan(&fixture.model, &fixture.instance)
            .expect("visible absolute model path");
        assert_eq!(spec.model_path, outside_path);
        assert!(
            spec.mounts
                .iter()
                .any(|mount| mount.source == spec.model_path && mount.read_only)
        );

        let mut fixture = Fixture::new();
        fixture.planner.gpus[0].running_compute_processes = 1;
        assert!(
            fixture
                .planner
                .plan(&fixture.model, &fixture.instance)
                .expect_err("busy GPU")
                .to_string()
                .contains("active compute")
        );
        fixture
            .planner
            .plan_existing(&fixture.model, &fixture.instance)
            .expect("an exactly owned running workload may account for the GPU process");
    }

    #[test]
    fn running_recovery_has_a_distinct_authoritative_state_contract() {
        let mut fixture = Fixture::new();
        fixture.instance.state = ModelInstanceState("running".to_string());
        fixture.planner.gpus[0].running_compute_processes = 1;

        fixture
            .planner
            .plan_running(&fixture.model, &fixture.instance)
            .expect("RUNNING adoption plan");
        assert!(
            fixture
                .planner
                .plan(&fixture.model, &fixture.instance)
                .expect_err("RUNNING must not authorize create planning")
                .to_string()
                .contains("STARTING")
        );
        assert!(
            fixture
                .planner
                .plan_existing(&fixture.model, &fixture.instance)
                .expect_err("STARTING adoption must remain state-specific")
                .to_string()
                .contains("STARTING")
        );
    }

    #[test]
    fn error_recovery_reconstructs_the_same_spec_without_authorizing_create() {
        let mut fixture = Fixture::new();
        let starting = fixture
            .planner
            .plan(&fixture.model, &fixture.instance)
            .expect("STARTING plan");
        fixture.instance.state = ModelInstanceState("error".to_string());
        fixture.planner.gpus[0].running_compute_processes = 1;

        let failed = fixture
            .planner
            .plan_error(&fixture.model, &fixture.instance)
            .expect("ERROR recovery plan");

        assert_eq!(failed, starting);
        assert!(
            fixture
                .planner
                .plan(&fixture.model, &fixture.instance)
                .expect_err("ERROR must not authorize create planning")
                .to_string()
                .contains("STARTING")
        );
    }

    #[tokio::test]
    async fn discovery_is_missing_or_idempotently_adopts_one_exact_container() {
        let fixture = Fixture::new();
        let spec = fixture.spec();
        let missing = fixture
            .planner
            .discover(&FakeRuntime::default(), &spec)
            .await
            .expect("missing discovery");
        assert_eq!(missing, OwnedContainer::Missing);

        let runtime = owned_runtime(&spec);
        let adopted = fixture
            .planner
            .discover(&runtime, &spec)
            .await
            .expect("adopt exact container");
        assert!(matches!(adopted, OwnedContainer::Present(_)));
        assert!(matches!(
            fixture
                .planner
                .discover(&runtime, &spec)
                .await
                .expect("repeat adoption"),
            OwnedContainer::Present(_)
        ));
        let filters = runtime.filters.lock().expect("filters");
        assert_eq!(
            filters[0].get(LABEL_MODEL_INSTANCE_ID).map(String::as_str),
            Some("301")
        );
        assert_eq!(filters[0].len(), 1);
    }

    #[tokio::test]
    async fn discovery_fails_closed_for_multiple_or_incomplete_ownership() {
        let fixture = Fixture::new();
        let spec = fixture.spec();
        let mut multiple = owned_runtime(&spec);
        multiple.listed.push(multiple.listed[0].clone());
        assert!(
            fixture
                .planner
                .discover(&multiple, &spec)
                .await
                .expect_err("multiple containers")
                .to_string()
                .contains("same workload identity")
        );

        let mut incomplete = owned_runtime(&spec);
        incomplete
            .inspected
            .get_mut("container-1")
            .expect("details")
            .labels
            .remove(LABEL_SPEC_HASH);
        assert!(
            fixture
                .planner
                .discover(&incomplete, &spec)
                .await
                .expect_err("missing spec hash")
                .to_string()
                .contains(LABEL_SPEC_HASH)
        );

        let mut conflicting = owned_runtime(&spec);
        conflicting
            .inspected
            .get_mut("container-1")
            .expect("details")
            .labels
            .insert(LABEL_SPEC_HASH.to_string(), "b".repeat(64));
        assert!(
            fixture
                .planner
                .discover(&conflicting, &spec)
                .await
                .expect_err("conflicting spec hash")
                .to_string()
                .contains("expected")
        );
    }

    #[tokio::test]
    async fn local_image_identity_must_match_the_frozen_digest() {
        let fixture = Fixture::new();
        let spec = fixture.spec();
        let runtime = FakeRuntime {
            image: Some(ImageIdentity {
                id: format!("sha256:{}", "a".repeat(64)),
                repo_digests: vec![IMAGE.to_string()],
                architecture: Some("amd64".to_string()),
                os: Some("linux".to_string()),
            }),
            ..Default::default()
        };
        fixture
            .planner
            .verify_local_image(&runtime, &spec)
            .await
            .expect("matching image");

        let wrong = FakeRuntime {
            image: Some(ImageIdentity {
                id: format!("sha256:{}", "b".repeat(64)),
                repo_digests: vec![],
                architecture: Some("amd64".to_string()),
                os: Some("linux".to_string()),
            }),
            ..Default::default()
        };
        assert!(
            fixture
                .planner
                .verify_local_image(&wrong, &spec)
                .await
                .expect_err("mismatched image")
                .to_string()
                .contains("identity")
        );
    }
}
