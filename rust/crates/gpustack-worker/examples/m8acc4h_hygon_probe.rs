use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use gpustack_runtime::docker::{
    BindMountSpec, ContainerDetails, ContainerDeviceMapping, ContainerLogOptions,
    ContainerRestartPolicy, ContainerRuntime, ContainerSpec, ContainerState, DockerDaemonInfo,
    DockerRuntime, ImageIdentity, RuntimeError,
};
use gpustack_worker::accelerator::{
    AcceleratorBackend, AcceleratorError, AcceleratorInventory, AcceleratorRegistry,
    AcceleratorSelection, BusyState, ContainerInjectionPlan, ContainerInjectorRegistry,
};
use gpustack_worker::workload::{
    LABEL_COMPONENT, LABEL_IMPLEMENTATION, LABEL_MODE, LABEL_OWNER_ID, LABEL_SCHEMA_VERSION,
    LABEL_SPEC_HASH, OwnershipError, WORKLOAD_SCHEMA_VERSION, verify_ownership_labels,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use thiserror::Error;

const LABEL_RUN_ID: &str = "io.gpustack.m8acc4h-run-id";
const READINESS_MARKER: &str = "m8acc4h-ready";
const MAX_LOG_BYTES: usize = 32 * 1024;
const OBSERVATION_SECS: u64 = 30;
const CONTAINER_SLEEP_SECS: u64 = 120;
const STOP_TIMEOUT_SECS: u64 = 5;
const READINESS_TIMEOUT_SECS: u64 = 60;

#[derive(Debug)]
struct ProbeArgs {
    docker_socket: PathBuf,
    image: String,
    run_id: String,
    gpu_index: u32,
    execute: bool,
}

#[derive(Debug, Error)]
enum ProbeError {
    #[error("invalid M8-ACC.4H probe argument: {0}")]
    Invalid(String),
    #[error(transparent)]
    Accelerator(#[from] AcceleratorError),
    #[error(transparent)]
    Runtime(#[from] RuntimeError),
    #[error(transparent)]
    Ownership(#[from] OwnershipError),
    #[error("M8-ACC.4H probe invariant failed: {0}")]
    Invariant(String),
    #[error("failed to serialize M8-ACC.4H identity or report: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("probe failed: {primary}; ownership-safe cleanup also failed: {cleanup}")]
    Cleanup {
        primary: Box<ProbeError>,
        cleanup: Box<ProbeError>,
    },
}

#[derive(Debug, Serialize)]
struct DiagnosticIdentity<'a> {
    schema_version: u8,
    mode: &'static str,
    owner_id: &'a str,
    run_id: &'a str,
    component: &'static str,
    image: &'a str,
    accelerator_backend: &'static str,
    accelerator_index: u32,
    accelerator_stable_id: &'a str,
    command: &'a [String],
    environment: &'a BTreeMap<String, String>,
    security_options: &'a [String],
    device_mappings: &'a [ContainerDeviceMapping],
    mounts: &'a [BindMountSpec],
    network_mode: &'static str,
    privileged: bool,
}

#[derive(Debug, Serialize)]
struct ProbeReport {
    mode: &'static str,
    run_id: String,
    daemon: DockerDaemonInfo,
    image: ImageIdentity,
    accelerator_index: u32,
    accelerator_stable_id: String,
    container_name: String,
    container_id: String,
    created_state: ContainerState,
    running_state: ContainerState,
    exited_state: ContainerState,
    device_mappings: Vec<ContainerDeviceMapping>,
    mounts: Vec<BindMountSpec>,
    environment: BTreeMap<String, String>,
    security_options: Vec<String>,
    logs: String,
    zero_residual: bool,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let result = parse_args(std::env::args().skip(1)).and_then(|arguments| {
        if arguments.execute {
            Ok(arguments)
        } else {
            Err(ProbeError::Invalid(
                "--execute is required; the probe never mutates Docker by default".to_string(),
            ))
        }
    });
    let result = match result {
        Ok(arguments) => execute_probe(arguments).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(report) => match serde_json::to_string_pretty(&report) {
            Ok(encoded) => {
                println!("{encoded}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn execute_probe(arguments: ProbeArgs) -> Result<ProbeReport, ProbeError> {
    validate_run_id(&arguments.run_id)?;
    immutable_digest(&arguments.image)?;

    let inventory: Arc<dyn AcceleratorInventory> = Arc::new(AcceleratorRegistry::system()?);
    let snapshot = inventory.snapshot()?;
    let backend = AcceleratorBackend::new(AcceleratorBackend::DTK)?;
    let mut matches = snapshot
        .devices
        .iter()
        .filter(|device| device.backend == backend && device.host_index == arguments.gpu_index);
    let target = matches.next().cloned().ok_or_else(|| {
        ProbeError::Invariant(format!(
            "DTK accelerator index {} is not present",
            arguments.gpu_index
        ))
    })?;
    if matches.next().is_some() {
        return Err(ProbeError::Invariant(format!(
            "DTK accelerator index {} is ambiguous",
            arguments.gpu_index
        )));
    }
    match target.busy {
        BusyState::Idle => {}
        BusyState::Busy { process_count } => {
            return Err(ProbeError::Invariant(format!(
                "DTK accelerator index {} has {process_count} compute processes",
                arguments.gpu_index
            )));
        }
        BusyState::Unknown { reason } => {
            return Err(ProbeError::Invariant(format!(
                "DTK accelerator index {} occupancy is unknown: {reason}",
                arguments.gpu_index
            )));
        }
    }

    let selection = AcceleratorSelection {
        backend: backend.clone(),
        host_index: target.host_index,
        stable_id: target.stable_id.clone(),
    };
    let injection = ContainerInjectorRegistry::system(Arc::clone(&inventory)).plan(&[selection])?;
    validate_injection_plan(&injection)?;
    let denied_device_paths = snapshot
        .devices
        .iter()
        .filter(|device| device.backend == backend && device.host_index != target.host_index)
        .flat_map(|device| device.container_device_paths.iter().cloned())
        .collect::<Vec<_>>();
    let spec = build_probe_spec(
        &arguments.image,
        &arguments.run_id,
        target.host_index,
        &target.stable_id,
        &denied_device_paths,
        injection,
    )?;

    let runtime = DockerRuntime::connect(&arguments.docker_socket, Duration::from_secs(10))?;
    let daemon = runtime.daemon_info().await?;
    let image = runtime.inspect_image(&arguments.image).await?;
    validate_image_identity(&arguments.image, &image)?;
    if find_container_optional(&runtime, &spec.name)
        .await?
        .is_some()
    {
        return Err(ProbeError::Invariant(format!(
            "container name already exists: {}",
            spec.name
        )));
    }
    let filters = ownership_filters(&spec.labels);
    if !runtime.list_containers(&filters).await?.is_empty() {
        return Err(ProbeError::Invariant(
            "a container already uses this M8-ACC.4H ownership tuple".to_string(),
        ));
    }

    let created = runtime.create_container(&spec).await?;
    let lifecycle = run_lifecycle(
        &runtime,
        &spec,
        &created.id,
        daemon,
        image,
        target.host_index,
        &target.stable_id,
    )
    .await;
    let cleanup = cleanup_owned_container(&runtime, &created.id, &spec.labels).await;
    match (lifecycle, cleanup) {
        (Ok(report), Ok(false)) => Ok(report),
        (Ok(_), Ok(true)) => Err(ProbeError::Invariant(
            "normal lifecycle returned before removing its container".to_string(),
        )),
        (Ok(_), Err(cleanup)) => Err(cleanup),
        (Err(primary), Ok(_)) => Err(primary),
        (Err(primary), Err(cleanup)) => Err(ProbeError::Cleanup {
            primary: Box::new(primary),
            cleanup: Box::new(cleanup),
        }),
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_lifecycle(
    runtime: &dyn ContainerRuntime,
    spec: &ContainerSpec,
    container_id: &str,
    daemon: DockerDaemonInfo,
    image: ImageIdentity,
    accelerator_index: u32,
    accelerator_stable_id: &str,
) -> Result<ProbeReport, ProbeError> {
    let created = runtime.inspect_container(container_id).await?;
    verify_ownership_labels(&spec.labels, &created.labels)?;
    require_state("created container", created.state, ContainerState::Created)?;

    runtime.start_container(container_id).await?;
    let running = runtime.inspect_container(container_id).await?;
    verify_ownership_labels(&spec.labels, &running.labels)?;
    require_state("started container", running.state, ContainerState::Running)?;
    wait_for_readiness_log(runtime, container_id).await?;
    let logs = collect_logs(runtime, container_id).await?;

    // Keep the container observable long enough for an independent Docker inspect in the harness.
    tokio::time::sleep(Duration::from_secs(OBSERVATION_SECS)).await;
    let still_running = runtime.inspect_container(container_id).await?;
    verify_ownership_labels(&spec.labels, &still_running.labels)?;
    require_state(
        "container after observation window",
        still_running.state,
        ContainerState::Running,
    )?;

    runtime
        .stop_container(container_id, STOP_TIMEOUT_SECS)
        .await?;
    let exited = runtime.inspect_container(container_id).await?;
    verify_ownership_labels(&spec.labels, &exited.labels)?;
    require_state("stopped container", exited.state, ContainerState::Exited)?;
    runtime.remove_container(container_id, false).await?;
    require_missing(runtime, container_id).await?;
    if !runtime
        .list_containers(&ownership_filters(&spec.labels))
        .await?
        .is_empty()
    {
        return Err(ProbeError::Invariant(
            "M8-ACC.4H ownership tuple still selects a container after removal".to_string(),
        ));
    }

    Ok(ProbeReport {
        mode: "m8acc4h-hygon-device-diagnostic",
        run_id: spec.labels.get(LABEL_RUN_ID).cloned().unwrap_or_default(),
        daemon,
        image,
        accelerator_index,
        accelerator_stable_id: accelerator_stable_id.to_string(),
        container_name: spec.name.clone(),
        container_id: container_id.to_string(),
        created_state: created.state,
        running_state: running.state,
        exited_state: exited.state,
        device_mappings: spec.device_mappings.clone(),
        mounts: spec.mounts.clone(),
        environment: spec.environment.clone(),
        security_options: spec.security_options.clone(),
        logs,
        zero_residual: true,
    })
}

async fn cleanup_owned_container(
    runtime: &dyn ContainerRuntime,
    container_id: &str,
    expected_labels: &BTreeMap<String, String>,
) -> Result<bool, ProbeError> {
    let details = match runtime.inspect_container(container_id).await {
        Ok(details) => details,
        Err(RuntimeError::NotFound { .. }) => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    // The captured container ID is not sufficient ownership proof during failure cleanup.
    verify_ownership_labels(expected_labels, &details.labels)?;
    match details.state {
        ContainerState::Running => {
            runtime
                .stop_container(container_id, STOP_TIMEOUT_SECS)
                .await?;
        }
        ContainerState::Created | ContainerState::Exited | ContainerState::Dead => {}
        state => {
            return Err(ProbeError::Invariant(format!(
                "refusing automatic cleanup while owned container is {state:?}"
            )));
        }
    }
    runtime.remove_container(container_id, false).await?;
    require_missing(runtime, container_id).await?;
    Ok(true)
}

fn validate_injection_plan(plan: &ContainerInjectionPlan) -> Result<(), ProbeError> {
    let expected_environment =
        BTreeMap::from([("HYGON_VISIBLE_DEVICES".to_string(), "void".to_string())]);
    let paths = plan
        .device_mappings
        .iter()
        .map(|mapping| mapping.path_on_host.as_path())
        .collect::<Vec<_>>();
    let expected_mount = BindMountSpec {
        source: PathBuf::from("/usr/local/hyhal"),
        target: PathBuf::from("/opt/hyhal"),
        read_only: true,
    };
    if !plan.device_requests.is_empty()
        || plan.mounts != [expected_mount]
        || plan.runtime.is_some()
        || plan.device_mappings.len() != 4
        || plan.environment != expected_environment
        || plan.security_options
            != [
                "seccomp=unconfined".to_string(),
                "label=disable".to_string(),
            ]
        || !paths.contains(&Path::new("/dev/kfd"))
        || !paths.contains(&Path::new("/dev/mkfd"))
        || plan.device_mappings.iter().any(|mapping| {
            mapping.path_on_host != mapping.path_in_container || mapping.cgroup_permissions != "rwm"
        })
    {
        return Err(ProbeError::Invariant(
            "live Hygon injection plan does not match the frozen single-DCU contract".to_string(),
        ));
    }
    Ok(())
}

fn build_probe_spec(
    image: &str,
    run_id: &str,
    accelerator_index: u32,
    accelerator_stable_id: &str,
    denied_device_paths: &[PathBuf],
    injection: ContainerInjectionPlan,
) -> Result<ContainerSpec, ProbeError> {
    validate_run_id(run_id)?;
    immutable_digest(image)?;
    validate_injection_plan(&injection)?;
    let owner_id = format!("m8acc4h-{run_id}");
    let command = build_container_command(&injection.device_mappings, denied_device_paths);
    let mut security_options = vec!["no-new-privileges:true".to_string()];
    for option in &injection.security_options {
        if !security_options.contains(option) {
            security_options.push(option.clone());
        }
    }
    let identity = DiagnosticIdentity {
        schema_version: WORKLOAD_SCHEMA_VERSION,
        mode: "diagnostic",
        owner_id: &owner_id,
        run_id,
        component: "hygon-device-probe",
        image,
        accelerator_backend: AcceleratorBackend::DTK,
        accelerator_index,
        accelerator_stable_id,
        command: &command,
        environment: &injection.environment,
        security_options: &security_options,
        device_mappings: &injection.device_mappings,
        mounts: &injection.mounts,
        network_mode: "none",
        privileged: false,
    };
    let spec_hash = hex_lower(&Sha256::digest(serde_json::to_vec(&identity)?));
    let labels = BTreeMap::from([
        (LABEL_IMPLEMENTATION.to_string(), "rust".to_string()),
        (
            LABEL_SCHEMA_VERSION.to_string(),
            WORKLOAD_SCHEMA_VERSION.to_string(),
        ),
        (LABEL_MODE.to_string(), "diagnostic".to_string()),
        (LABEL_OWNER_ID.to_string(), owner_id),
        (
            LABEL_COMPONENT.to_string(),
            "hygon-device-probe".to_string(),
        ),
        (LABEL_SPEC_HASH.to_string(), spec_hash),
        (LABEL_RUN_ID.to_string(), run_id.to_string()),
    ]);
    Ok(ContainerSpec {
        name: format!("gpustack-rs-m8acc4h-{run_id}"),
        image: image.to_string(),
        command,
        user: None,
        environment: injection.environment,
        labels,
        mounts: injection.mounts,
        network_mode: "none".to_string(),
        shm_size_bytes: 64 * 1024 * 1024,
        privileged: false,
        security_options,
        device_requests: Vec::new(),
        device_mappings: injection.device_mappings,
        runtime: None,
        restart_policy: ContainerRestartPolicy::No,
        auto_remove: false,
        stop_timeout_secs: STOP_TIMEOUT_SECS,
    })
}

fn build_container_command(allowed: &[ContainerDeviceMapping], denied: &[PathBuf]) -> Vec<String> {
    let mut script = String::from(
        "set -o errexit -o nounset -o pipefail\n\
         test \"${HYGON_VISIBLE_DEVICES}\" = void\n",
    );
    for mapping in allowed {
        script.push_str(&format!(
            "test -c {}\n",
            shell_quote(&mapping.path_in_container)
        ));
    }
    for path in denied {
        script.push_str(&format!("test ! -e {}\n", shell_quote(path)));
    }
    script.push_str(
        "printf 'container_device_nodes\\n'\n\
         find /dev/dri -maxdepth 1 -type c -printf '%f\\n' | sort\n\
         python -u -c 'import torch; print(\"torch_runtime=\" + str(torch.version.hip), flush=True); count = torch.cuda.device_count(); print(\"torch_device_count=\" + str(count), flush=True); assert count == 1, f\"expected one DTK device, got {count}\"'\n\
         printf 'm8acc4h-ready\\n'\n",
    );
    script.push_str(&format!("sleep {CONTAINER_SLEEP_SECS}\n"));
    vec!["/bin/bash".to_string(), "-ceu".to_string(), script]
}

fn shell_quote(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\"'\"'"))
}

async fn find_container_optional(
    runtime: &dyn ContainerRuntime,
    name: &str,
) -> Result<Option<ContainerDetails>, ProbeError> {
    let entries = runtime.list_containers(&BTreeMap::new()).await?;
    let matches = entries
        .into_iter()
        .filter(|entry| entry.names.iter().any(|candidate| candidate == name))
        .collect::<Vec<_>>();
    if matches.len() > 1 {
        return Err(ProbeError::Invariant(format!(
            "multiple containers report the same name {name}: {}",
            matches.len()
        )));
    }
    match matches.first() {
        Some(entry) => Ok(Some(runtime.inspect_container(&entry.id).await?)),
        None => Ok(None),
    }
}

async fn wait_for_readiness_log(
    runtime: &dyn ContainerRuntime,
    container_id: &str,
) -> Result<(), ProbeError> {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(READINESS_TIMEOUT_SECS);
    loop {
        let logs = collect_logs(runtime, container_id).await?;
        if logs.contains(READINESS_MARKER) {
            return Ok(());
        }
        let details = runtime.inspect_container(container_id).await?;
        if details.state != ContainerState::Running {
            return Err(ProbeError::Invariant(format!(
                "diagnostic container became {:?} before readiness: {}",
                details.state, logs
            )));
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(ProbeError::Invariant(format!(
                "diagnostic container did not emit the readiness marker within {READINESS_TIMEOUT_SECS} seconds: {logs}"
            )));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn collect_logs(
    runtime: &dyn ContainerRuntime,
    container_id: &str,
) -> Result<String, ProbeError> {
    let mut logs = runtime.logs(
        container_id,
        ContainerLogOptions {
            follow: false,
            since_unix: 0,
            tail: "all".to_string(),
            timestamps: false,
        },
    );
    let mut collected = Vec::new();
    while let Some(line) = logs.next().await {
        let line = line?;
        let remaining = MAX_LOG_BYTES.saturating_sub(collected.len());
        collected.extend(line.message.into_iter().take(remaining));
        if collected.len() >= MAX_LOG_BYTES {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&collected).into_owned())
}

async fn require_missing(
    runtime: &dyn ContainerRuntime,
    container_id: &str,
) -> Result<(), ProbeError> {
    match runtime.inspect_container(container_id).await {
        Err(RuntimeError::NotFound { .. }) => Ok(()),
        Ok(_) => Err(ProbeError::Invariant(
            "container still exists after removal".to_string(),
        )),
        Err(error) => Err(error.into()),
    }
}

fn require_state(
    operation: &str,
    actual: ContainerState,
    expected: ContainerState,
) -> Result<(), ProbeError> {
    if actual == expected {
        Ok(())
    } else {
        Err(ProbeError::Invariant(format!(
            "{operation} state is {actual:?}, expected {expected:?}"
        )))
    }
}

fn validate_image_identity(requested: &str, image: &ImageIdentity) -> Result<(), ProbeError> {
    let requested_digest = immutable_digest(requested)?;
    let matches = image.id.strip_prefix("sha256:") == Some(requested_digest)
        || image.repo_digests.iter().any(|candidate| {
            candidate == requested
                || candidate
                    .rsplit_once("@sha256:")
                    .is_some_and(|(_, digest)| digest == requested_digest)
        });
    if !matches {
        return Err(ProbeError::Invariant(
            "cached image identity does not match the requested digest".to_string(),
        ));
    }
    if image.os.as_deref() != Some("linux")
        || !matches!(image.architecture.as_deref(), Some("amd64" | "x86_64"))
    {
        return Err(ProbeError::Invariant(
            "M8-ACC.4H image must target Linux amd64".to_string(),
        ));
    }
    Ok(())
}

fn immutable_digest(image: &str) -> Result<&str, ProbeError> {
    let (repository, digest) = image.rsplit_once("@sha256:").ok_or_else(|| {
        ProbeError::Invalid("--image must use repository@sha256:<64 hex>".to_string())
    })?;
    if repository.is_empty()
        || digest.len() != 64
        || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(ProbeError::Invalid(
            "--image must use repository@sha256:<64 hex>".to_string(),
        ));
    }
    Ok(digest)
}

fn validate_run_id(run_id: &str) -> Result<(), ProbeError> {
    if run_id.is_empty()
        || run_id.len() > 32
        || !run_id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(ProbeError::Invalid(
            "--run-id must contain 1-32 lowercase ASCII letters, digits, or '-'".to_string(),
        ));
    }
    Ok(())
}

fn parse_args(arguments: impl IntoIterator<Item = String>) -> Result<ProbeArgs, ProbeError> {
    let mut docker_socket = None;
    let mut image = None;
    let mut run_id = None;
    let mut gpu_index = None;
    let mut execute = false;
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--docker-socket" => docker_socket = arguments.next().map(PathBuf::from),
            "--image" => image = arguments.next(),
            "--run-id" => run_id = arguments.next(),
            "--gpu-index" => {
                let value = arguments.next().ok_or_else(|| {
                    ProbeError::Invalid("--gpu-index requires a value".to_string())
                })?;
                gpu_index = Some(value.parse().map_err(|_| {
                    ProbeError::Invalid("--gpu-index must be an unsigned integer".to_string())
                })?);
            }
            "--execute" if !execute => execute = true,
            _ => {
                return Err(ProbeError::Invalid(format!(
                    "unknown or repeated argument: {argument}"
                )));
            }
        }
    }
    Ok(ProbeArgs {
        docker_socket: docker_socket
            .ok_or_else(|| ProbeError::Invalid("--docker-socket is required".to_string()))?,
        image: image.ok_or_else(|| ProbeError::Invalid("--image is required".to_string()))?,
        run_id: run_id.ok_or_else(|| ProbeError::Invalid("--run-id is required".to_string()))?,
        gpu_index: gpu_index
            .ok_or_else(|| ProbeError::Invalid("--gpu-index is required".to_string()))?,
        execute,
    })
}

fn ownership_filters(labels: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    [LABEL_OWNER_ID, LABEL_RUN_ID]
        .into_iter()
        .filter_map(|label| {
            labels
                .get(label)
                .map(|value| (label.to_string(), value.clone()))
        })
        .collect()
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX[(byte >> 4) as usize]));
        output.push(char::from(HEX[(byte & 0x0f) as usize]));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMAGE: &str = "example.invalid/hygon@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn injection_plan() -> ContainerInjectionPlan {
        ContainerInjectionPlan {
            device_mappings: [
                "/dev/kfd",
                "/dev/mkfd",
                "/dev/dri/card1",
                "/dev/dri/renderD128",
            ]
            .into_iter()
            .map(|path| ContainerDeviceMapping {
                path_on_host: PathBuf::from(path),
                path_in_container: PathBuf::from(path),
                cgroup_permissions: "rwm".to_string(),
            })
            .collect(),
            environment: BTreeMap::from([(
                "HYGON_VISIBLE_DEVICES".to_string(),
                "void".to_string(),
            )]),
            mounts: vec![BindMountSpec {
                source: PathBuf::from("/usr/local/hyhal"),
                target: PathBuf::from("/opt/hyhal"),
                read_only: true,
            }],
            security_options: vec![
                "seccomp=unconfined".to_string(),
                "label=disable".to_string(),
            ],
            ..ContainerInjectionPlan::default()
        }
    }

    #[test]
    fn execution_gate_is_required_before_runtime_initialization() {
        let arguments = parse_args(
            [
                "--docker-socket",
                "/var/run/docker.sock",
                "--image",
                IMAGE,
                "--run-id",
                "dcu0-test",
                "--gpu-index",
                "0",
            ]
            .into_iter()
            .map(str::to_string),
        )
        .expect("parse offline arguments");

        assert!(!arguments.execute);
    }

    #[test]
    fn diagnostic_spec_is_single_dcu_non_privileged_and_networkless() {
        let spec = build_probe_spec(
            IMAGE,
            "dcu0-test",
            0,
            "GPU-test",
            &[
                PathBuf::from("/dev/dri/card2"),
                PathBuf::from("/dev/dri/renderD129"),
            ],
            injection_plan(),
        )
        .expect("build diagnostic spec");

        assert_eq!(spec.name, "gpustack-rs-m8acc4h-dcu0-test");
        assert_eq!(spec.network_mode, "none");
        assert!(!spec.privileged);
        assert_eq!(
            spec.mounts,
            [BindMountSpec {
                source: PathBuf::from("/usr/local/hyhal"),
                target: PathBuf::from("/opt/hyhal"),
                read_only: true,
            }]
        );
        assert!(spec.device_requests.is_empty());
        assert!(spec.runtime.is_none());
        assert_eq!(spec.device_mappings.len(), 4);
        assert_eq!(
            spec.security_options,
            vec![
                "no-new-privileges:true".to_string(),
                "seccomp=unconfined".to_string(),
                "label=disable".to_string(),
            ]
        );
        let command = spec.command.join(" ");
        assert!(command.contains(READINESS_MARKER));
        assert!(command.contains("python -u"));
        assert!(command.contains("torch.cuda.device_count()"));
        assert!(!command.contains("torch.cuda.get_device_name"));
        assert!(command.contains("test ! -e '/dev/dri/card2'"));
        assert!(command.contains("test ! -e '/dev/dri/renderD129'"));
    }

    #[test]
    fn complete_diagnostic_tuple_rejects_the_wrong_owner() {
        let spec = build_probe_spec(IMAGE, "dcu0-test", 0, "GPU-test", &[], injection_plan())
            .expect("build diagnostic spec");
        verify_ownership_labels(&spec.labels, &spec.labels).expect("matching tuple");
        let mut wrong = spec.labels.clone();
        wrong.insert(LABEL_OWNER_ID.to_string(), "another-owner".to_string());

        assert!(matches!(
            verify_ownership_labels(&wrong, &spec.labels),
            Err(OwnershipError::Mismatch { label, .. }) if label == LABEL_OWNER_ID
        ));
    }
}
