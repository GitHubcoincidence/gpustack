use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use gpustack_runtime::docker::{BindMountSpec, ContainerRestartPolicy, ContainerSpec};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::accelerator::{AcceleratorBackend, AcceleratorSelection, ContainerInjectionPlan};

pub const WORKLOAD_SCHEMA_VERSION: u8 = 2;
pub const ACCELERATOR_WORKLOAD_SCHEMA_VERSION: u8 = 3;
pub const LABEL_IMPLEMENTATION: &str = "io.gpustack.implementation";
pub const LABEL_SCHEMA_VERSION: &str = "io.gpustack.schema-version";
pub const LABEL_MODE: &str = "io.gpustack.mode";
pub const LABEL_OWNER_ID: &str = "io.gpustack.owner-id";
pub const LABEL_COMPONENT: &str = "io.gpustack.component";
pub const LABEL_SPEC_HASH: &str = "io.gpustack.spec-hash";
pub const LABEL_LAB_ID: &str = "io.gpustack.lab-id";
pub const LABEL_WORKER_UUID: &str = "io.gpustack.worker-uuid";
pub const LABEL_MODEL_INSTANCE_ID: &str = "io.gpustack.model-instance-id";

const LAB_BIND_ADDRESS: &str = "127.0.0.1";
const NETWORK_MODE: &str = "host";
const SHM_SIZE_BYTES: u64 = 10 * 1024 * 1024 * 1024;
const HEALTH_PATH: &str = "/v1/models";
const HEALTH_INTERVAL_SECS: u64 = 2;
const HEALTH_DEADLINE_SECS: u64 = 600;
const STOP_TIMEOUT_SECS: u64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadMode {
    Lab,
    Managed,
}

impl WorkloadMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Lab => "lab",
            Self::Managed => "managed",
        }
    }

    fn container_prefix(self) -> &'static str {
        match self {
            Self::Lab => "gpustack-rs-lab",
            Self::Managed => "gpustack-rs-managed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadGpu {
    pub uuid: String,
    pub host_index: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadMount {
    pub source: String,
    pub target: String,
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadHealthCheck {
    pub path: String,
    pub interval_secs: u64,
    pub deadline_secs: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VllmDtype {
    Auto,
    Half,
    Float16,
    Bfloat16,
    Float,
    Float32,
}

impl VllmDtype {
    fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Half => "half",
            Self::Float16 => "float16",
            Self::Bfloat16 => "bfloat16",
            Self::Float => "float",
            Self::Float32 => "float32",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VllmExtraArg {
    pub flag: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct VllmOptions {
    pub max_model_len: Option<u32>,
    pub gpu_memory_utilization: Option<f64>,
    pub dtype: Option<VllmDtype>,
    pub trust_remote_code: bool,
    pub enforce_eager: bool,
    pub extra_args: Vec<VllmExtraArg>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_argv: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkloadSpecV2 {
    pub schema_version: u8,
    pub mode: WorkloadMode,
    pub owner_id: String,
    pub deployment_id: String,
    pub container_name: String,
    pub model_path: String,
    pub served_model_name: String,
    pub requested_image: String,
    pub resolved_image_digest: String,
    #[serde(default, skip_serializing_if = "AcceleratorBackend::is_cuda")]
    pub accelerator_backend: AcceleratorBackend,
    pub gpus: Vec<WorkloadGpu>,
    pub service_host: String,
    pub service_port: u16,
    pub tensor_parallel_size: u32,
    pub container_user: String,
    pub vllm: VllmOptions,
    pub environment: BTreeMap<String, String>,
    pub mounts: Vec<WorkloadMount>,
    pub shm_size_bytes: u64,
    pub network_mode: String,
    pub privileged: bool,
    pub security_options: Vec<String>,
    pub health: WorkloadHealthCheck,
    pub labels: BTreeMap<String, String>,
    pub spec_hash: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkloadBuildRequest {
    pub mode: WorkloadMode,
    pub owner_id: String,
    pub deployment_id: String,
    pub managed_worker_uuid: Option<String>,
    pub model_path: PathBuf,
    pub cache_path: PathBuf,
    pub served_model_name: String,
    pub requested_image: String,
    pub resolved_image_digest: String,
    pub accelerator_backend: AcceleratorBackend,
    pub gpus: Vec<WorkloadGpu>,
    pub service_host: String,
    pub service_port: u16,
    pub tensor_parallel_size: u32,
    pub container_user: String,
    pub vllm: VllmOptions,
    pub environment: BTreeMap<String, String>,
}

#[derive(Debug, Error)]
pub enum WorkloadError {
    #[error("invalid workload request: {0}")]
    Invalid(String),
    #[error("cannot serialize normalized workload: {0}")]
    Serialize(#[from] serde_json::Error),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum OwnershipError {
    #[error("container is missing ownership label {label}")]
    Missing { label: String },
    #[error("container ownership label {label} is {actual}, expected {expected}")]
    Mismatch {
        label: String,
        expected: String,
        actual: String,
    },
}

impl WorkloadSpecV2 {
    pub fn build(request: WorkloadBuildRequest) -> Result<Self, WorkloadError> {
        validate_request(&request)?;

        let schema_version = schema_version_for_backend(&request.accelerator_backend);

        let model_path = path_string(&request.model_path, "model path")?;
        let cache_path = path_string(&request.cache_path, "cache path")?;
        let mut environment = request.environment;
        environment.insert("HOME".to_string(), format!("{cache_path}/home"));
        environment.insert("LOGNAME".to_string(), "gpustack".to_string());
        environment.insert("USER".to_string(), "gpustack".to_string());
        environment.insert("HF_HOME".to_string(), format!("{cache_path}/huggingface"));
        environment.insert("TORCH_HOME".to_string(), format!("{cache_path}/torch"));
        environment.insert("VLLM_CACHE_ROOT".to_string(), format!("{cache_path}/vllm"));
        environment.insert("XDG_CACHE_HOME".to_string(), format!("{cache_path}/xdg"));

        let mut mounts = vec![
            WorkloadMount {
                source: model_path.clone(),
                target: model_path.clone(),
                read_only: true,
            },
            WorkloadMount {
                source: cache_path.clone(),
                target: cache_path,
                read_only: false,
            },
        ];
        mounts.sort_by(|left, right| left.target.cmp(&right.target));

        let mut labels = BTreeMap::from([
            (LABEL_IMPLEMENTATION.to_string(), "rust".to_string()),
            (
                LABEL_SCHEMA_VERSION.to_string(),
                schema_version.to_string(),
            ),
            (LABEL_MODE.to_string(), request.mode.as_str().to_string()),
            (LABEL_OWNER_ID.to_string(), request.owner_id.clone()),
            (LABEL_COMPONENT.to_string(), "vllm".to_string()),
        ]);
        match request.mode {
            WorkloadMode::Lab => {
                labels.insert(LABEL_LAB_ID.to_string(), request.deployment_id.clone());
            }
            WorkloadMode::Managed => {
                labels.insert(
                    LABEL_WORKER_UUID.to_string(),
                    request
                        .managed_worker_uuid
                        .clone()
                        .expect("managed UUID was validated"),
                );
                labels.insert(
                    LABEL_MODEL_INSTANCE_ID.to_string(),
                    request.deployment_id.clone(),
                );
            }
        }

        let mut spec = Self {
            schema_version,
            mode: request.mode,
            owner_id: request.owner_id,
            deployment_id: request.deployment_id.clone(),
            container_name: format!(
                "{}-{}",
                request.mode.container_prefix(),
                request.deployment_id
            ),
            model_path,
            served_model_name: request.served_model_name,
            requested_image: request.requested_image,
            resolved_image_digest: request.resolved_image_digest,
            accelerator_backend: request.accelerator_backend,
            gpus: request.gpus,
            service_host: request.service_host,
            service_port: request.service_port,
            tensor_parallel_size: request.tensor_parallel_size,
            container_user: request.container_user,
            vllm: request.vllm,
            environment,
            mounts,
            shm_size_bytes: SHM_SIZE_BYTES,
            network_mode: NETWORK_MODE.to_string(),
            privileged: false,
            security_options: vec!["no-new-privileges:true".to_string()],
            health: WorkloadHealthCheck {
                path: HEALTH_PATH.to_string(),
                interval_secs: HEALTH_INTERVAL_SECS,
                deadline_secs: HEALTH_DEADLINE_SECS,
            },
            labels,
            spec_hash: String::new(),
        };
        let spec_hash = spec.compute_spec_hash()?;
        spec.labels
            .insert(LABEL_SPEC_HASH.to_string(), spec_hash.clone());
        spec.spec_hash = spec_hash;
        Ok(spec)
    }

    pub fn vllm_command(&self) -> Vec<String> {
        let mut command = vec![
            "vllm".to_string(),
            "serve".to_string(),
            self.model_path.clone(),
            "--host".to_string(),
            self.service_host.clone(),
            "--port".to_string(),
            self.service_port.to_string(),
            "--served-model-name".to_string(),
            self.served_model_name.clone(),
            "--tensor-parallel-size".to_string(),
            self.tensor_parallel_size.to_string(),
        ];
        if let Some(value) = self.vllm.max_model_len {
            command.extend(["--max-model-len".to_string(), value.to_string()]);
        }
        if let Some(value) = self.vllm.gpu_memory_utilization {
            command.extend(["--gpu-memory-utilization".to_string(), value.to_string()]);
        }
        if let Some(value) = self.vllm.dtype {
            command.extend(["--dtype".to_string(), value.as_str().to_string()]);
        }
        if self.vllm.trust_remote_code {
            command.push("--trust-remote-code".to_string());
        }
        if self.vllm.enforce_eager {
            command.push("--enforce-eager".to_string());
        }
        for argument in &self.vllm.extra_args {
            command.push(argument.flag.clone());
            if let Some(value) = &argument.value {
                command.push(value.clone());
            }
        }
        command.extend(self.vllm.extra_argv.iter().cloned());
        command
    }

    pub fn accelerator_selections(&self) -> Vec<AcceleratorSelection> {
        self.gpus
            .iter()
            .map(|gpu| AcceleratorSelection {
                backend: self.accelerator_backend.clone(),
                host_index: gpu.host_index,
                stable_id: gpu.uuid.clone(),
            })
            .collect()
    }

    pub fn container_spec(
        &self,
        injection: &ContainerInjectionPlan,
    ) -> Result<ContainerSpec, WorkloadError> {
        let mut environment = self.environment.clone();
        for (key, value) in &injection.environment {
            if environment.insert(key.clone(), value.clone()).is_some() {
                return invalid(format!(
                    "accelerator injection conflicts with environment variable {key}"
                ));
            }
        }
        let mut mounts: Vec<BindMountSpec> = self
            .mounts
            .iter()
            .map(|mount| BindMountSpec {
                source: PathBuf::from(&mount.source),
                target: PathBuf::from(&mount.target),
                read_only: mount.read_only,
            })
            .collect();
        let mut mount_targets: BTreeSet<PathBuf> =
            mounts.iter().map(|mount| mount.target.clone()).collect();
        for mount in &injection.mounts {
            if !mount_targets.insert(mount.target.clone()) {
                return invalid(format!(
                    "accelerator injection conflicts with mount target {}",
                    mount.target.display()
                ));
            }
            mounts.push(mount.clone());
        }
        mounts.sort_by(|left, right| left.target.cmp(&right.target));
        let mut device_targets = BTreeSet::new();
        for mapping in &injection.device_mappings {
            if !device_targets.insert(mapping.path_in_container.as_path()) {
                return invalid(format!(
                    "accelerator injection repeats device target {}",
                    mapping.path_in_container.display()
                ));
            }
        }
        let mut security_options = self.security_options.clone();
        for option in &injection.security_options {
            if !security_options.contains(option) {
                security_options.push(option.clone());
            }
        }
        Ok(ContainerSpec {
            name: self.container_name.clone(),
            image: self.resolved_image_digest.clone(),
            command: self.vllm_command(),
            user: Some(self.container_user.clone()),
            environment,
            labels: self.labels.clone(),
            mounts,
            network_mode: self.network_mode.clone(),
            shm_size_bytes: self.shm_size_bytes,
            privileged: self.privileged,
            security_options,
            device_requests: injection.device_requests.clone(),
            device_mappings: injection.device_mappings.clone(),
            runtime: injection.runtime.clone(),
            restart_policy: ContainerRestartPolicy::No,
            auto_remove: false,
            stop_timeout_secs: STOP_TIMEOUT_SECS,
        })
    }

    /// Verifies that persisted workload identity still matches its normalized contents.
    pub fn verify_integrity(&self) -> Result<(), WorkloadError> {
        if self.schema_version != schema_version_for_backend(&self.accelerator_backend) {
            return invalid("workload schema version does not match its accelerator backend");
        }
        validate_gpu_contract(
            self.mode,
            &self.accelerator_backend,
            &self.gpus,
            self.tensor_parallel_size,
        )?;
        let required = [
            (LABEL_IMPLEMENTATION, "rust".to_string()),
            (LABEL_SCHEMA_VERSION, self.schema_version.to_string()),
            (LABEL_MODE, self.mode.as_str().to_string()),
            (LABEL_OWNER_ID, self.owner_id.clone()),
            (LABEL_COMPONENT, "vllm".to_string()),
            (LABEL_SPEC_HASH, self.spec_hash.clone()),
        ];
        for (label, expected) in required {
            if self.labels.get(label) != Some(&expected) {
                return invalid(format!(
                    "persisted workload label {label} does not match normalized identity"
                ));
            }
        }
        match self.mode {
            WorkloadMode::Lab => {
                if self.labels.get(LABEL_LAB_ID) != Some(&self.deployment_id)
                    || self.labels.contains_key(LABEL_WORKER_UUID)
                    || self.labels.contains_key(LABEL_MODEL_INSTANCE_ID)
                {
                    return invalid("persisted Lab workload labels are inconsistent");
                }
            }
            WorkloadMode::Managed => {
                if self.labels.get(LABEL_MODEL_INSTANCE_ID) != Some(&self.deployment_id)
                    || self.labels.contains_key(LABEL_LAB_ID)
                    || !self.labels.contains_key(LABEL_WORKER_UUID)
                {
                    return invalid("persisted Managed workload labels are inconsistent");
                }
            }
        }
        if self.compute_spec_hash()? != self.spec_hash {
            return invalid("persisted workload spec hash does not match normalized contents");
        }
        Ok(())
    }

    /// Mutations compare every identity-bearing label instead of trusting a name or local record.
    pub fn verify_ownership(
        &self,
        actual: &BTreeMap<String, String>,
    ) -> Result<(), OwnershipError> {
        verify_ownership_labels(&self.labels, actual)
    }

    /// The hash input omits its own value so identity remains stable after the label is attached.
    fn compute_spec_hash(&self) -> Result<String, serde_json::Error> {
        let mut labels = self.labels.clone();
        labels.remove(LABEL_SPEC_HASH);
        let input = WorkloadHashInput {
            schema_version: self.schema_version,
            mode: self.mode,
            owner_id: &self.owner_id,
            deployment_id: &self.deployment_id,
            container_name: &self.container_name,
            model_path: &self.model_path,
            served_model_name: &self.served_model_name,
            requested_image: &self.requested_image,
            resolved_image_digest: &self.resolved_image_digest,
            accelerator_backend: &self.accelerator_backend,
            gpus: &self.gpus,
            service_host: &self.service_host,
            service_port: self.service_port,
            tensor_parallel_size: self.tensor_parallel_size,
            container_user: &self.container_user,
            vllm: &self.vllm,
            environment: &self.environment,
            mounts: &self.mounts,
            shm_size_bytes: self.shm_size_bytes,
            network_mode: &self.network_mode,
            privileged: self.privileged,
            security_options: &self.security_options,
            health: &self.health,
            labels,
        };
        let encoded = serde_json::to_vec(&input)?;
        Ok(hex_lower(&Sha256::digest(encoded)))
    }
}

/// Mutating callers provide the complete expected tuple instead of selecting trusted labels.
pub fn verify_ownership_labels(
    expected: &BTreeMap<String, String>,
    actual: &BTreeMap<String, String>,
) -> Result<(), OwnershipError> {
    for (label, expected_value) in expected {
        let Some(actual_value) = actual.get(label) else {
            return Err(OwnershipError::Missing {
                label: label.clone(),
            });
        };
        if actual_value != expected_value {
            return Err(OwnershipError::Mismatch {
                label: label.clone(),
                expected: expected_value.clone(),
                actual: actual_value.clone(),
            });
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct WorkloadHashInput<'a> {
    schema_version: u8,
    mode: WorkloadMode,
    owner_id: &'a str,
    deployment_id: &'a str,
    container_name: &'a str,
    model_path: &'a str,
    served_model_name: &'a str,
    requested_image: &'a str,
    resolved_image_digest: &'a str,
    #[serde(skip_serializing_if = "AcceleratorBackend::is_cuda")]
    accelerator_backend: &'a AcceleratorBackend,
    gpus: &'a [WorkloadGpu],
    service_host: &'a str,
    service_port: u16,
    tensor_parallel_size: u32,
    container_user: &'a str,
    vllm: &'a VllmOptions,
    environment: &'a BTreeMap<String, String>,
    mounts: &'a [WorkloadMount],
    shm_size_bytes: u64,
    network_mode: &'a str,
    privileged: bool,
    security_options: &'a [String],
    health: &'a WorkloadHealthCheck,
    labels: BTreeMap<String, String>,
}

fn validate_request(request: &WorkloadBuildRequest) -> Result<(), WorkloadError> {
    validate_identifier("owner ID", &request.owner_id)?;
    validate_identifier("deployment ID", &request.deployment_id)?;
    if request.served_model_name.trim().is_empty() {
        return invalid("served model name must be non-empty");
    }
    validate_absolute_path("model path", &request.model_path)?;
    validate_absolute_path("cache path", &request.cache_path)?;
    if request.requested_image.trim().is_empty() {
        return invalid("requested image must be non-empty");
    }
    validate_digest(&request.resolved_image_digest)?;
    validate_gpu_contract(
        request.mode,
        &request.accelerator_backend,
        &request.gpus,
        request.tensor_parallel_size,
    )?;
    if request.service_port == 0 {
        return invalid("service port must be greater than zero");
    }
    validate_container_user(&request.container_user)?;
    match request.mode {
        WorkloadMode::Lab => {
            if request.service_host != LAB_BIND_ADDRESS {
                return invalid("Lab workloads must bind to 127.0.0.1");
            }
            if request.managed_worker_uuid.is_some() {
                return invalid("Lab workloads cannot carry a managed Worker UUID");
            }
        }
        WorkloadMode::Managed => {
            let Some(worker_uuid) = request.managed_worker_uuid.as_deref() else {
                return invalid("Managed workloads require a Worker UUID");
            };
            validate_identifier("Worker UUID", worker_uuid)?;
            if request.service_host.trim().is_empty() {
                return invalid("Managed workloads require a bind address");
            }
        }
    }
    if request.vllm.max_model_len == Some(0) {
        return invalid("maximum model length must be greater than zero");
    }
    if let Some(value) = request.vllm.gpu_memory_utilization
        && (!value.is_finite() || value <= 0.0 || value > 1.0)
    {
        return invalid("GPU memory utilization must be finite and in (0, 1]");
    }
    for (key, value) in &request.environment {
        if key.is_empty() || key.contains('=') || key.contains('\0') || value.contains('\0') {
            return invalid("environment entries must be non-empty and contain no NUL or '=' key");
        }
        if matches!(
            key.as_str(),
            "HOME"
                | "LOGNAME"
                | "USER"
                | "HF_HOME"
                | "TORCH_HOME"
                | "VLLM_CACHE_ROOT"
                | "XDG_CACHE_HOME"
        ) {
            return invalid("runtime identity and cache environment are controlled by the Worker");
        }
    }
    for argument in &request.vllm.extra_args {
        validate_extra_arg(argument)?;
    }
    validate_extra_argv(&request.vllm.extra_argv)?;
    Ok(())
}

fn validate_gpu_contract(
    mode: WorkloadMode,
    backend: &AcceleratorBackend,
    gpus: &[WorkloadGpu],
    tensor_parallel_size: u32,
) -> Result<(), WorkloadError> {
    if !matches!(
        AcceleratorBackend::new(backend.as_str().to_owned()),
        Ok(ref normalized) if normalized == backend
    ) {
        return invalid("accelerator backend must use its normalized identifier");
    }
    match mode {
        WorkloadMode::Lab if gpus.len() != 1 || tensor_parallel_size != 1 => {
            return invalid("Lab workloads require exactly one GPU and tensor parallel size 1");
        }
        WorkloadMode::Managed
            if !(1..=2).contains(&gpus.len()) || tensor_parallel_size != gpus.len() as u32 =>
        {
            return invalid(
                "Managed workloads require one or two GPUs and matching tensor parallel size",
            );
        }
        _ => {}
    }
    if !backend.is_cuda() && (gpus.len() != 1 || tensor_parallel_size != 1) {
        return invalid(
            "non-CUDA workloads currently require exactly one accelerator and tensor parallel size 1",
        );
    }

    let mut uuids = BTreeSet::new();
    let mut host_indexes = BTreeSet::new();
    for gpu in gpus {
        if gpu.uuid.is_empty()
            || gpu.uuid.trim() != gpu.uuid
            || gpu.uuid.chars().any(char::is_control)
        {
            return invalid("accelerator identity must be non-empty and normalized");
        }
        if backend.is_cuda() && !gpu.uuid.starts_with("GPU-") {
            return invalid("GPU identity must use a stable NVIDIA UUID");
        }
        if !uuids.insert(gpu.uuid.as_str()) {
            return invalid("GPU UUIDs must be distinct");
        }
        if !host_indexes.insert(gpu.host_index) {
            return invalid("GPU host indexes must be distinct");
        }
    }
    // A canonical order keeps the manifest, Docker request, and spec hash deterministic.
    if gpus
        .windows(2)
        .any(|pair| pair[0].host_index >= pair[1].host_index)
    {
        return invalid("GPU host indexes must be strictly increasing");
    }
    Ok(())
}

fn schema_version_for_backend(backend: &AcceleratorBackend) -> u8 {
    if backend.is_cuda() {
        WORKLOAD_SCHEMA_VERSION
    } else {
        ACCELERATOR_WORKLOAD_SCHEMA_VERSION
    }
}

fn validate_container_user(value: &str) -> Result<(), WorkloadError> {
    let Some((uid, gid)) = value.split_once(':') else {
        return invalid("container user must use numeric UID:GID form");
    };
    if uid.is_empty()
        || gid.is_empty()
        || !uid.bytes().all(|byte| byte.is_ascii_digit())
        || !gid.bytes().all(|byte| byte.is_ascii_digit())
        || uid.parse::<u32>().is_err()
        || gid.parse::<u32>().is_err()
    {
        return invalid("container user must use numeric UID:GID form");
    }
    Ok(())
}

fn validate_extra_arg(argument: &VllmExtraArg) -> Result<(), WorkloadError> {
    validate_extra_flag(&argument.flag)?;
    if argument
        .value
        .as_deref()
        .is_some_and(|value| value.starts_with("--") || value.contains('\0'))
    {
        return invalid("extra vLLM argument value cannot inject another flag or contain NUL");
    }
    Ok(())
}

const PROTECTED_VLLM_FLAGS: &[&str] = &[
    "--host",
    "--port",
    "--served-model-name",
    "--served_model_name",
    "--tensor-parallel-size",
    "--tensor_parallel_size",
    "--pipeline-parallel-size",
    "--pipeline_parallel_size",
    "--data-parallel-size",
    "--data_parallel_size",
    "--distributed-executor-backend",
    "--distributed_executor_backend",
    "--device",
    "--model",
    "--model-tag",
    "--model_tag",
    "--download-dir",
    "--download_dir",
    "--max-model-len",
    "--max_model_len",
    "--gpu-memory-utilization",
    "--gpu_memory_utilization",
    "--dtype",
    "--trust-remote-code",
    "--trust_remote_code",
    "--enforce-eager",
    "--enforce_eager",
    "--api-key",
    "--api_key",
    "--ssl-keyfile",
    "--ssl_keyfile",
    "--ssl-certfile",
    "--ssl_certfile",
    "--config",
];

fn validate_extra_flag(flag: &str) -> Result<(), WorkloadError> {
    if !flag.starts_with("--")
        || flag.len() <= 2
        || flag.contains('=')
        || flag.chars().any(char::is_whitespace)
    {
        return invalid("extra vLLM arguments must use a standalone --flag");
    }
    if PROTECTED_VLLM_FLAGS.contains(&flag) {
        return invalid("extra vLLM argument overrides a Worker-controlled option");
    }
    Ok(())
}

fn validate_extra_argv(arguments: &[String]) -> Result<(), WorkloadError> {
    let mut saw_flag = false;
    for argument in arguments {
        if argument.contains('\0') {
            return invalid("extra vLLM argv cannot contain NUL");
        }
        if argument.starts_with("--") {
            let flag = argument
                .split_once('=')
                .map_or(argument.as_str(), |(flag, _)| flag);
            validate_extra_flag(flag)?;
            saw_flag = true;
            continue;
        }
        if argument == "--"
            || (argument.starts_with('-') && argument.parse::<f64>().is_err())
            || !saw_flag
        {
            return invalid("extra vLLM argv values must follow a valid --flag");
        }
    }
    Ok(())
}

fn validate_identifier(name: &str, value: &str) -> Result<(), WorkloadError> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_.".contains(character))
    {
        return invalid(format!(
            "{name} must contain 1-64 ASCII letters, digits, '-', '_', or '.'"
        ));
    }
    Ok(())
}

fn validate_absolute_path(name: &str, path: &Path) -> Result<(), WorkloadError> {
    if !path.is_absolute() {
        return invalid(format!("{name} must be absolute"));
    }
    path_string(path, name).map(|_| ())
}

fn path_string(path: &Path, name: &str) -> Result<String, WorkloadError> {
    path.to_str()
        .map(str::to_string)
        .ok_or_else(|| WorkloadError::Invalid(format!("{name} must be valid UTF-8")))
}

fn validate_digest(value: &str) -> Result<(), WorkloadError> {
    let digest = value
        .rsplit_once("@sha256:")
        .map(|(_, digest)| digest)
        .or_else(|| value.strip_prefix("sha256:"));
    if digest.is_none_or(|digest| {
        digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    }) {
        return invalid("resolved image must contain an immutable SHA-256 digest");
    }
    Ok(())
}

fn invalid<T>(message: impl Into<String>) -> Result<T, WorkloadError> {
    Err(WorkloadError::Invalid(message.into()))
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 0x0f) as usize] as char);
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accelerator::ContainerInjectorRegistry;

    const DIGEST: &str =
        "runner@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn container_spec(spec: &WorkloadSpecV2) -> ContainerSpec {
        let injection = ContainerInjectorRegistry::nvidia()
            .plan(&spec.accelerator_selections())
            .expect("NVIDIA injection");
        spec.container_spec(&injection).expect("container spec")
    }

    fn request() -> WorkloadBuildRequest {
        WorkloadBuildRequest {
            mode: WorkloadMode::Lab,
            owner_id: "owner-1".to_string(),
            deployment_id: "deployment-1".to_string(),
            managed_worker_uuid: None,
            model_path: PathBuf::from("/models/Qwen-7B"),
            cache_path: PathBuf::from("/state/cache/deployment-1"),
            served_model_name: "qwen-7b".to_string(),
            requested_image: "runner:fixed".to_string(),
            resolved_image_digest: DIGEST.to_string(),
            accelerator_backend: AcceleratorBackend::cuda(),
            gpus: vec![WorkloadGpu {
                uuid: "GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3".to_string(),
                host_index: 0,
            }],
            service_host: LAB_BIND_ADDRESS.to_string(),
            service_port: 42000,
            tensor_parallel_size: 1,
            container_user: "1004:1004".to_string(),
            vllm: VllmOptions {
                max_model_len: Some(8192),
                gpu_memory_utilization: Some(0.8),
                dtype: Some(VllmDtype::Auto),
                trust_remote_code: true,
                enforce_eager: false,
                extra_args: vec![VllmExtraArg {
                    flag: "--disable-log-requests".to_string(),
                    value: None,
                }],
                extra_argv: Vec::new(),
            },
            environment: BTreeMap::from([
                ("B_KEY".to_string(), "b".to_string()),
                ("A_KEY".to_string(), "a".to_string()),
            ]),
        }
    }

    fn managed_request() -> WorkloadBuildRequest {
        let mut request = request();
        request.mode = WorkloadMode::Managed;
        request.managed_worker_uuid = Some("worker-uuid-1".to_string());
        request.service_host = "10.213.80.90".to_string();
        request
    }

    #[test]
    fn normalized_hash_is_stable_and_attached_as_an_ownership_label() {
        let first = WorkloadSpecV2::build(request()).expect("build workload");
        let mut reversed = request();
        reversed.environment = BTreeMap::from([
            ("A_KEY".to_string(), "a".to_string()),
            ("B_KEY".to_string(), "b".to_string()),
        ]);
        let second = WorkloadSpecV2::build(reversed).expect("build workload");

        assert_eq!(first.spec_hash, second.spec_hash);
        assert_eq!(first.spec_hash.len(), 64);
        assert_eq!(first.labels.get(LABEL_SPEC_HASH), Some(&first.spec_hash));
    }

    #[test]
    fn non_cuda_workload_uses_versioned_backend_identity() {
        let mut request = managed_request();
        request.accelerator_backend = AcceleratorBackend::dtk();
        request.gpus[0].uuid = "GPU-hygon-fixture".to_string();

        let spec = WorkloadSpecV2::build(request).expect("build DTK workload");
        let serialized = serde_json::to_value(&spec).expect("serialize DTK workload");

        assert_eq!(spec.schema_version, ACCELERATOR_WORKLOAD_SCHEMA_VERSION);
        assert_eq!(spec.accelerator_backend, AcceleratorBackend::dtk());
        assert_eq!(serialized["accelerator_backend"], "dtk");
        assert_eq!(
            spec.labels.get(LABEL_SCHEMA_VERSION).map(String::as_str),
            Some("3")
        );
        assert_eq!(
            spec.accelerator_selections()[0].backend,
            AcceleratorBackend::dtk()
        );
        spec.verify_integrity().expect("DTK workload integrity");
    }

    #[test]
    fn non_cuda_workload_rejects_multiple_accelerators() {
        let mut request = managed_request();
        request.accelerator_backend = AcceleratorBackend::dtk();
        request.gpus.push(WorkloadGpu {
            uuid: "GPU-hygon-second".to_string(),
            host_index: 1,
        });
        request.tensor_parallel_size = 2;

        assert!(
            WorkloadSpecV2::build(request)
                .expect_err("multi-DCU workload")
                .to_string()
                .contains("non-CUDA workloads currently require exactly one accelerator")
        );
    }

    #[test]
    fn persisted_workload_rejects_a_non_normalized_accelerator_backend() {
        let mut request = managed_request();
        request.accelerator_backend = AcceleratorBackend::dtk();
        request.gpus[0].uuid = "GPU-hygon-fixture".to_string();
        let spec = WorkloadSpecV2::build(request).expect("build DTK workload");
        let mut value = serde_json::to_value(spec).expect("serialize DTK workload");
        value["accelerator_backend"] = serde_json::json!("DTK");
        let persisted = serde_json::from_value::<WorkloadSpecV2>(value)
            .expect("deserialize persisted workload");

        assert!(
            persisted
                .verify_integrity()
                .expect_err("non-normalized backend")
                .to_string()
                .contains("normalized identifier")
        );
    }

    #[test]
    fn empty_generic_argv_keeps_the_legacy_vllm_manifest_shape() {
        let value = serde_json::to_value(VllmOptions::default()).expect("serialize options");

        assert!(value.get("extra_argv").is_none());
    }

    #[test]
    fn identity_changes_change_the_spec_hash() {
        let first = WorkloadSpecV2::build(request()).expect("build workload");
        let mut changed = request();
        changed.service_port = 42001;
        let changed = WorkloadSpecV2::build(changed).expect("build changed workload");

        assert_ne!(first.spec_hash, changed.spec_hash);

        let mut changed = request();
        changed.container_user = "1005:1005".to_string();
        let changed = WorkloadSpecV2::build(changed).expect("build changed workload");

        assert_ne!(first.spec_hash, changed.spec_hash);
    }

    #[test]
    fn spec_hash_does_not_hash_itself() {
        let mut spec = WorkloadSpecV2::build(request()).expect("build workload");
        let original = spec.spec_hash.clone();
        spec.labels
            .insert(LABEL_SPEC_HASH.to_string(), "not-the-real-hash".to_string());

        assert_eq!(spec.compute_spec_hash().expect("recompute hash"), original);
    }

    #[test]
    fn vllm_command_has_one_controlled_model_and_endpoint() {
        let spec = WorkloadSpecV2::build(request()).expect("build workload");

        assert_eq!(
            spec.vllm_command(),
            vec![
                "vllm",
                "serve",
                "/models/Qwen-7B",
                "--host",
                "127.0.0.1",
                "--port",
                "42000",
                "--served-model-name",
                "qwen-7b",
                "--tensor-parallel-size",
                "1",
                "--max-model-len",
                "8192",
                "--gpu-memory-utilization",
                "0.8",
                "--dtype",
                "auto",
                "--trust-remote-code",
                "--disable-log-requests",
            ]
        );
    }

    #[test]
    fn qwen_chat_template_is_preserved_as_one_vllm_argument_value() {
        let template = include_str!("../../../fixtures/m5e/qwen-7b-chatml.jinja")
            .trim_end_matches(['\r', '\n']);
        let mut request = request();
        request.vllm.extra_args = vec![VllmExtraArg {
            flag: "--chat-template".to_string(),
            value: Some(template.to_string()),
        }];

        let spec = WorkloadSpecV2::build(request).expect("build Qwen workload");
        let command = spec.vllm_command();
        let template_position = command
            .iter()
            .position(|argument| argument == "--chat-template")
            .expect("chat template flag");

        assert_eq!(
            command.get(template_position + 1).map(String::as_str),
            Some(template)
        );
        assert!(spec.verify_integrity().is_ok());
    }

    #[test]
    fn protected_raw_vllm_flags_fail_closed() {
        let mut request = request();
        request.vllm.extra_args = vec![VllmExtraArg {
            flag: "--port".to_string(),
            value: Some("9999".to_string()),
        }];

        let error = WorkloadSpecV2::build(request).expect_err("port override must fail");

        assert!(error.to_string().contains("Worker-controlled"));
    }

    #[test]
    fn generic_vllm_argv_preserves_order_repetition_and_multiple_values() {
        let mut request = request();
        request.vllm.extra_argv = vec![
            "--lora-modules".to_string(),
            "adapter-a".to_string(),
            "adapter-b".to_string(),
            "--disable-log-requests".to_string(),
            "--disable-log-requests".to_string(),
            "--rope-scaling={\"type\": \"linear\", \"factor\": 2}".to_string(),
        ];

        let spec = WorkloadSpecV2::build(request).expect("build generic vLLM argv");
        let command = spec.vllm_command();

        assert!(command.ends_with(&spec.vllm.extra_argv));
        assert!(spec.verify_integrity().is_ok());
    }

    #[test]
    fn generic_vllm_argv_rejects_protected_flags_and_orphan_values() {
        for arguments in [
            vec!["--host=0.0.0.0".to_string()],
            vec!["--tensor_parallel_size=2".to_string()],
            vec!["--config".to_string(), "/tmp/vllm.yaml".to_string()],
            vec!["orphan".to_string()],
        ] {
            let mut request = request();
            request.vllm.extra_argv = arguments;

            assert!(WorkloadSpecV2::build(request).is_err());
        }
    }

    #[test]
    fn ownership_requires_every_identity_label_and_hash() {
        let spec = WorkloadSpecV2::build(request()).expect("build workload");
        let mut actual = spec.labels.clone();
        spec.verify_ownership(&actual).expect("matching labels");

        actual.insert(LABEL_OWNER_ID.to_string(), "other-owner".to_string());
        assert!(matches!(
            spec.verify_ownership(&actual),
            Err(OwnershipError::Mismatch { label, .. }) if label == LABEL_OWNER_ID
        ));

        actual = spec.labels.clone();
        actual.remove(LABEL_SPEC_HASH);
        assert!(matches!(
            spec.verify_ownership(&actual),
            Err(OwnershipError::Missing { label }) if label == LABEL_SPEC_HASH
        ));
    }

    #[test]
    fn persisted_spec_integrity_rejects_content_or_identity_label_drift() {
        let spec = WorkloadSpecV2::build(request()).expect("valid Lab spec");
        spec.verify_integrity().expect("intact spec");

        let mut content_drift = spec.clone();
        content_drift.service_port += 1;
        assert!(content_drift.verify_integrity().is_err());

        let mut label_drift = spec;
        label_drift
            .labels
            .insert(LABEL_OWNER_ID.to_string(), "another-owner".to_string());
        assert!(label_drift.verify_integrity().is_err());
    }

    #[test]
    fn container_plan_uses_digest_uuid_and_least_privilege_defaults() {
        let spec = WorkloadSpecV2::build(request()).expect("build workload");
        let container = container_spec(&spec);

        assert_eq!(container.image, DIGEST);
        assert_eq!(container.user.as_deref(), Some("1004:1004"));
        assert_eq!(container.network_mode, "host");
        assert_eq!(container.shm_size_bytes, SHM_SIZE_BYTES);
        assert!(!container.privileged);
        assert!(!container.auto_remove);
        assert_eq!(container.security_options, vec!["no-new-privileges:true"]);
        assert_eq!(
            container.device_requests[0].device_ids,
            vec!["GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3"]
        );
        let model_mount = container
            .mounts
            .iter()
            .find(|mount| mount.source == Path::new("/models/Qwen-7B"))
            .expect("model mount");
        assert!(model_mount.read_only);
        assert_eq!(
            container.environment.get("USER").map(String::as_str),
            Some("gpustack")
        );
        assert_eq!(
            container.environment.get("LOGNAME").map(String::as_str),
            Some("gpustack")
        );
        assert_eq!(
            container.environment.get("HOME").map(String::as_str),
            Some("/state/cache/deployment-1/home")
        );
    }

    #[test]
    fn accelerator_injection_cannot_override_workload_identity() {
        let spec = WorkloadSpecV2::build(request()).expect("build workload");
        let environment_conflict = ContainerInjectionPlan {
            environment: BTreeMap::from([("HOME".to_owned(), "/other".to_owned())]),
            ..ContainerInjectionPlan::default()
        };
        let mount_conflict = ContainerInjectionPlan {
            mounts: vec![BindMountSpec {
                source: PathBuf::from("/other"),
                target: PathBuf::from(&spec.model_path),
                read_only: true,
            }],
            ..ContainerInjectionPlan::default()
        };

        assert!(spec.container_spec(&environment_conflict).is_err());
        assert!(spec.container_spec(&mount_conflict).is_err());
    }

    #[test]
    fn accelerator_security_options_extend_the_workload_baseline() {
        let spec = WorkloadSpecV2::build(request()).expect("build workload");
        let injection = ContainerInjectionPlan {
            security_options: vec![
                "seccomp=unconfined".to_owned(),
                "label=disable".to_owned(),
                "no-new-privileges:true".to_owned(),
            ],
            ..ContainerInjectionPlan::default()
        };

        let container = spec.container_spec(&injection).expect("container spec");

        assert_eq!(
            container.security_options,
            [
                "no-new-privileges:true",
                "seccomp=unconfined",
                "label=disable",
            ]
        );
    }

    #[test]
    fn lab_rejects_relative_paths_mutable_images_and_multiple_gpus() {
        let mut relative = request();
        relative.model_path = PathBuf::from("models/Qwen-7B");
        assert!(WorkloadSpecV2::build(relative).is_err());

        let mut mutable = request();
        mutable.resolved_image_digest = "runner:latest".to_string();
        assert!(WorkloadSpecV2::build(mutable).is_err());

        let mut multi = request();
        multi.gpus.push(WorkloadGpu {
            uuid: "GPU-second".to_string(),
            host_index: 1,
        });
        multi.tensor_parallel_size = 2;
        assert!(WorkloadSpecV2::build(multi).is_err());

        let mut named_user = request();
        named_user.container_user = "gpustack".to_string();
        assert!(WorkloadSpecV2::build(named_user).is_err());
    }

    #[test]
    fn managed_dual_gpu_contract_reaches_vllm_docker_and_workload_identity() {
        let mut request = managed_request();
        request.gpus.push(WorkloadGpu {
            uuid: "GPU-b1f89e65-e9c4-26f5-a306-8a520df07708".to_string(),
            host_index: 1,
        });
        request.tensor_parallel_size = 2;
        let spec = WorkloadSpecV2::build(request).expect("dual-GPU Managed workload");

        assert_eq!(
            spec.gpus
                .iter()
                .map(|gpu| gpu.host_index)
                .collect::<Vec<_>>(),
            [0, 1]
        );
        assert!(
            spec.vllm_command()
                .windows(2)
                .any(|pair| pair == ["--tensor-parallel-size", "2"])
        );
        assert_eq!(
            container_spec(&spec).device_requests[0].device_ids,
            [
                "GPU-52e4ed55-c51a-56cc-7478-44e056a0b3b3",
                "GPU-b1f89e65-e9c4-26f5-a306-8a520df07708",
            ]
        );
        spec.verify_integrity().expect("dual-GPU integrity");

        let mut reordered = spec.clone();
        reordered.gpus.reverse();
        assert_ne!(
            reordered.compute_spec_hash().expect("reordered hash"),
            spec.spec_hash
        );
        assert!(reordered.verify_integrity().is_err());

        let mut changed_uuid = spec.clone();
        changed_uuid.gpus[1].uuid = "GPU-other".to_string();
        assert_ne!(
            changed_uuid.compute_spec_hash().expect("changed UUID hash"),
            spec.spec_hash
        );

        let mut changed_tp = spec.clone();
        changed_tp.tensor_parallel_size = 1;
        assert_ne!(
            changed_tp.compute_spec_hash().expect("changed TP hash"),
            spec.spec_hash
        );
        assert!(changed_tp.verify_integrity().is_err());
    }

    #[test]
    fn managed_gpu_contract_rejects_duplicates_reverse_order_and_tp_mismatch() {
        let second = WorkloadGpu {
            uuid: "GPU-second".to_string(),
            host_index: 1,
        };

        let mut duplicate_uuid = managed_request();
        duplicate_uuid.gpus.push(WorkloadGpu {
            uuid: duplicate_uuid.gpus[0].uuid.clone(),
            host_index: 1,
        });
        duplicate_uuid.tensor_parallel_size = 2;
        assert!(WorkloadSpecV2::build(duplicate_uuid).is_err());

        let mut duplicate_index = managed_request();
        duplicate_index.gpus.push(WorkloadGpu {
            uuid: "GPU-second".to_string(),
            host_index: 0,
        });
        duplicate_index.tensor_parallel_size = 2;
        assert!(WorkloadSpecV2::build(duplicate_index).is_err());

        let mut reverse_order = managed_request();
        reverse_order.gpus[0].host_index = 1;
        reverse_order.gpus.push(WorkloadGpu {
            host_index: 0,
            ..second.clone()
        });
        reverse_order.tensor_parallel_size = 2;
        assert!(WorkloadSpecV2::build(reverse_order).is_err());

        let mut mismatch = managed_request();
        mismatch.gpus.push(second);
        assert!(WorkloadSpecV2::build(mismatch).is_err());
    }

    #[test]
    fn managed_mode_adds_worker_and_model_instance_labels() {
        let request = managed_request();
        let spec = WorkloadSpecV2::build(request).expect("managed workload");

        assert_eq!(
            spec.labels.get(LABEL_WORKER_UUID).map(String::as_str),
            Some("worker-uuid-1")
        );
        assert_eq!(
            spec.labels.get(LABEL_MODEL_INSTANCE_ID).map(String::as_str),
            Some("deployment-1")
        );
        assert!(!spec.labels.contains_key(LABEL_LAB_ID));
    }
}
