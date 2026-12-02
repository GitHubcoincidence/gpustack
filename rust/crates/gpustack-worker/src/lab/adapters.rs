use std::fs;
use std::net::TcpListener;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::accelerator::{AcceleratorInventory, AcceleratorRegistry, BusyState};
use crate::runtime_core::{VllmHealthFuture, VllmHealthProbe};

use super::{
    ClockFuture, LabClock, LabError, LabFuture, LabGpu, LabGpuProbe, LabHttpClient, LabIdSource,
    LabInferRequest, LabInferenceKind, ModelPathResolver, PortProbe,
};

#[derive(Debug, Default)]
pub struct FsModelPathResolver;

impl ModelPathResolver for FsModelPathResolver {
    fn resolve(&self, requested: &Path) -> Result<PathBuf, LabError> {
        if !requested.is_absolute()
            || requested
                .components()
                .any(|component| matches!(component, Component::ParentDir | Component::CurDir))
        {
            return Err(LabError::Invalid(
                "Lab model path must be absolute and normalized".to_string(),
            ));
        }
        let canonical = fs::canonicalize(requested).map_err(|error| {
            LabError::filesystem("canonicalize Lab model path", requested, error)
        })?;
        if !canonical.is_dir() {
            return Err(LabError::Invalid(
                "Lab model path must resolve to a directory".to_string(),
            ));
        }
        Ok(canonical)
    }
}

#[derive(Clone)]
pub struct RegistryLabGpuProbe {
    inventory: Arc<dyn AcceleratorInventory>,
}

impl RegistryLabGpuProbe {
    pub fn nvidia() -> Result<Self, LabError> {
        let registry =
            AcceleratorRegistry::system().map_err(|error| LabError::Gpu(error.to_string()))?;
        Ok(Self::new(Arc::new(registry)))
    }

    pub fn new<I>(inventory: Arc<I>) -> Self
    where
        I: AcceleratorInventory + 'static,
    {
        Self { inventory }
    }
}

impl LabGpuProbe for RegistryLabGpuProbe {
    fn resolve(&self, selector: &str) -> Result<LabGpu, LabError> {
        let snapshot = self
            .inventory
            .snapshot()
            .map_err(|error| LabError::Gpu(error.to_string()))?;
        let index_selector = selector.parse::<u32>().ok();
        let mut selected = None;
        for device in snapshot.devices {
            if index_selector == Some(device.host_index) || selector == device.stable_id {
                if selected.is_some() {
                    return Err(LabError::Gpu(
                        "GPU selector matched more than one device".to_string(),
                    ));
                }
                let running_compute_processes = match device.busy {
                    BusyState::Idle => 0,
                    BusyState::Busy { process_count } => process_count,
                    BusyState::Unknown { reason } => {
                        return Err(LabError::Gpu(format!(
                            "cannot determine whether {} accelerator {} is idle: {reason}",
                            device.backend,
                            device.stable_id
                        )));
                    }
                };
                selected = Some(LabGpu {
                    backend: device.backend,
                    host_index: device.host_index,
                    uuid: device.stable_id,
                    runtime_version: device.runtime_version,
                    arch_family: device.arch_family,
                    running_compute_processes,
                });
            }
        }
        selected.ok_or_else(|| LabError::Gpu(format!("GPU selector was not found: {selector}")))
    }
}

#[derive(Debug, Default)]
pub struct TcpPortProbe;

impl PortProbe for TcpPortProbe {
    fn is_available(&self, host: &str, port: u16) -> Result<bool, LabError> {
        match TcpListener::bind((host, port)) {
            Ok(listener) => {
                drop(listener);
                Ok(true)
            }
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => Ok(false),
            Err(error) => Err(LabError::Invalid(format!(
                "cannot test Lab port {host}:{port}: {error}"
            ))),
        }
    }
}

#[derive(Debug, Default)]
pub struct SystemLabClock;

impl LabClock for SystemLabClock {
    fn now_unix(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    fn sleep(&self, duration: Duration) -> ClockFuture<'_> {
        Box::pin(tokio::time::sleep(duration))
    }
}

#[derive(Debug, Default)]
pub struct KernelUuidSource;

impl LabIdSource for KernelUuidSource {
    fn next_id(&self) -> Result<String, LabError> {
        let path = Path::new("/proc/sys/kernel/random/uuid");
        let value = fs::read_to_string(path)
            .map_err(|error| LabError::filesystem("read kernel UUID", path, error))?;
        let value = value.trim();
        if value.len() != 36
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
        {
            return Err(LabError::Unsafe(
                "kernel UUID source returned an invalid identifier".to_string(),
            ));
        }
        Ok(value.to_string())
    }
}

#[derive(Clone)]
pub struct ReqwestLabHttpClient {
    client: reqwest::Client,
}

impl ReqwestLabHttpClient {
    pub fn new(timeout: Duration) -> Result<Self, LabError> {
        let client = reqwest::Client::builder()
            .no_proxy()
            .timeout(timeout)
            .build()
            .map_err(|error| LabError::Http(error.to_string()))?;
        Ok(Self { client })
    }
}

#[derive(Deserialize)]
struct ModelsResponse {
    data: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct ModelEntry {
    id: String,
}

impl VllmHealthProbe for ReqwestLabHttpClient {
    fn models<'a>(&'a self, endpoint: &'a str) -> VllmHealthFuture<'a> {
        Box::pin(async move {
            let response = self
                .client
                .get(format!("{endpoint}/v1/models"))
                .send()
                .await
                .map_err(|error| error.to_string())?;
            if response.status() != StatusCode::OK {
                return Err(format!(
                    "vLLM models endpoint returned HTTP {}",
                    response.status().as_u16()
                ));
            }
            let response = response
                .json::<ModelsResponse>()
                .await
                .map_err(|error| error.to_string())?;
            Ok(response.data.into_iter().map(|model| model.id).collect())
        })
    }
}

impl LabHttpClient for ReqwestLabHttpClient {
    fn infer<'a>(
        &'a self,
        endpoint: &'a str,
        model: &'a str,
        request: &'a LabInferRequest,
    ) -> LabFuture<'a, Value> {
        Box::pin(async move {
            let (path, body) = match request.kind {
                LabInferenceKind::Chat => (
                    "/v1/chat/completions",
                    json!({
                        "model": model,
                        "messages": [{"role": "user", "content": request.prompt}],
                        "max_tokens": request.max_tokens,
                    }),
                ),
                LabInferenceKind::Completion => (
                    "/v1/completions",
                    json!({
                        "model": model,
                        "prompt": request.prompt,
                        "max_tokens": request.max_tokens,
                    }),
                ),
            };
            let response = self
                .client
                .post(format!("{endpoint}{path}"))
                .json(&body)
                .send()
                .await
                .map_err(|error| LabError::Http(error.to_string()))?;
            let status = response.status();
            if status != StatusCode::OK {
                return Err(LabError::Http(format!(
                    "vLLM inference endpoint returned HTTP {}",
                    status.as_u16()
                )));
            }
            response
                .json::<Value>()
                .await
                .map_err(|error| LabError::Http(error.to_string()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accelerator::{
        AcceleratorBackend, AcceleratorDevice, AcceleratorError, AcceleratorSnapshot,
    };

    struct FakeInventory(AcceleratorSnapshot);

    impl AcceleratorInventory for FakeInventory {
        fn snapshot(&self) -> Result<AcceleratorSnapshot, AcceleratorError> {
            Ok(self.0.clone())
        }
    }

    fn cuda_device(busy: BusyState) -> AcceleratorDevice {
        AcceleratorDevice {
            backend: AcceleratorBackend::cuda(),
            vendor: "NVIDIA".to_owned(),
            host_index: 0,
            device_index: 0,
            device_chip_index: 0,
            name: "NVIDIA A100".to_owned(),
            stable_id: "GPU-fixture".to_owned(),
            driver_version: Some("580.178.04".to_owned()),
            runtime_version: Some("13.0".to_owned()),
            arch_family: Some("Ampere".to_owned()),
            compute_capability: Some("8.0".to_owned()),
            core_total: Some(6912),
            core_utilization_rate: Some(0.0),
            memory_total: Some(80 * 1024 * 1024 * 1024),
            memory_used: Some(0),
            temperature: Some(30.0),
            busy,
            container_device_paths: Vec::new(),
        }
    }

    #[test]
    fn registry_gpu_probe_maps_known_busy_state() {
        let probe = RegistryLabGpuProbe::new(Arc::new(FakeInventory(AcceleratorSnapshot {
            devices: vec![cuda_device(BusyState::Busy { process_count: 2 })],
        })));

        let gpu = probe.resolve("0").expect("resolved CUDA device");

        assert_eq!(gpu.uuid, "GPU-fixture");
        assert_eq!(gpu.running_compute_processes, 2);
    }

    #[test]
    fn registry_gpu_probe_resolves_a_dtk_device() {
        let mut device = cuda_device(BusyState::Idle);
        device.backend = AcceleratorBackend::dtk();
        device.vendor = "Hygon".to_owned();
        device.stable_id = "GPU-hygon-fixture".to_owned();
        let probe = RegistryLabGpuProbe::new(Arc::new(FakeInventory(AcceleratorSnapshot {
            devices: vec![device],
        })));

        let gpu = probe.resolve("0").expect("resolved DTK device");

        assert_eq!(gpu.backend, AcceleratorBackend::dtk());
        assert_eq!(gpu.uuid, "GPU-hygon-fixture");
    }

    #[test]
    fn registry_gpu_probe_fails_closed_when_busy_state_is_unknown() {
        let probe = RegistryLabGpuProbe::new(Arc::new(FakeInventory(AcceleratorSnapshot {
            devices: vec![cuda_device(BusyState::Unknown {
                reason: "process query unavailable".to_owned(),
            })],
        })));

        let error = probe
            .resolve("GPU-fixture")
            .expect_err("unknown busy state");

        assert!(error.to_string().contains("cannot determine"));
    }

    #[test]
    fn model_path_resolver_follows_symlinks_to_visible_directories() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let root = directory.path().join("models");
        let outside = directory.path().join("outside");
        fs::create_dir_all(&root).expect("model root");
        fs::create_dir_all(&outside).expect("outside directory");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, root.join("escape")).expect("symlink");
            let resolved = FsModelPathResolver
                .resolve(&root.join("escape"))
                .expect("visible symlink target");
            assert_eq!(resolved, fs::canonicalize(outside).expect("canonical path"));
        }
    }

    #[test]
    fn model_path_resolver_accepts_any_visible_absolute_directory() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let root = directory.path().join("models");
        let model = root.join("demo");
        fs::create_dir_all(&model).expect("model directory");

        let resolved = FsModelPathResolver
            .resolve(&model)
            .expect("visible model path");

        assert_eq!(resolved, fs::canonicalize(model).expect("canonical path"));
    }
}
