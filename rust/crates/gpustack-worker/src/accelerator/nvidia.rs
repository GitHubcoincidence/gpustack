use gpustack_runtime::docker::ContainerDeviceRequest;
use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;

use super::{
    AcceleratorBackend, AcceleratorDevice, AcceleratorError, AcceleratorProvider,
    AcceleratorSelection, BusyState, ContainerInjectionPlan, ContainerInjector,
};

pub struct NvidiaContainerInjector {
    backend: AcceleratorBackend,
}

impl NvidiaContainerInjector {
    #[must_use]
    pub fn new() -> Self {
        Self {
            backend: AcceleratorBackend::cuda(),
        }
    }
}

impl Default for NvidiaContainerInjector {
    fn default() -> Self {
        Self::new()
    }
}

impl ContainerInjector for NvidiaContainerInjector {
    fn backend(&self) -> &AcceleratorBackend {
        &self.backend
    }

    fn plan(
        &self,
        selections: &[AcceleratorSelection],
    ) -> Result<ContainerInjectionPlan, AcceleratorError> {
        if selections.is_empty() {
            return Err(AcceleratorError::InvalidSelection(
                "NVIDIA injection requires at least one accelerator".to_owned(),
            ));
        }
        if selections.iter().any(|selection| {
            selection.backend != self.backend || !selection.stable_id.starts_with("GPU-")
        }) {
            return Err(AcceleratorError::InvalidSelection(
                "NVIDIA injection requires CUDA devices with stable GPU UUIDs".to_owned(),
            ));
        }
        Ok(ContainerInjectionPlan {
            device_requests: vec![ContainerDeviceRequest {
                driver: "nvidia".to_owned(),
                device_ids: selections
                    .iter()
                    .map(|selection| selection.stable_id.clone())
                    .collect(),
                capabilities: vec![vec!["gpu".to_owned()]],
            }],
            ..ContainerInjectionPlan::default()
        })
    }
}

pub struct NvidiaProvider {
    backend: AcceleratorBackend,
    nvml: Nvml,
    driver_version: String,
    runtime_version: String,
}

impl NvidiaProvider {
    pub fn new() -> Result<Self, AcceleratorError> {
        let backend = AcceleratorBackend::cuda();
        // Retaining one handle avoids racing library shutdown with concurrent
        // resource and reconciliation snapshots.
        let nvml = Nvml::init().map_err(|error| AcceleratorError::provider(&backend, error))?;
        let driver_version = nvml
            .sys_driver_version()
            .map_err(|error| AcceleratorError::provider(&backend, error))?;
        let runtime_version = format_cuda_version(
            nvml.sys_cuda_driver_version()
                .map_err(|error| AcceleratorError::provider(&backend, error))?,
        );
        Ok(Self {
            backend,
            nvml,
            driver_version,
            runtime_version,
        })
    }
}

impl AcceleratorProvider for NvidiaProvider {
    fn backend(&self) -> &AcceleratorBackend {
        &self.backend
    }

    fn snapshot(&self) -> Result<Vec<AcceleratorDevice>, AcceleratorError> {
        let count = self
            .nvml
            .device_count()
            .map_err(|error| AcceleratorError::provider(&self.backend, error))?;
        let mut devices = Vec::with_capacity(count as usize);
        for index in 0..count {
            let device = self.nvml.device_by_index(index).map_err(|error| {
                AcceleratorError::device_field(&self.backend, index, "device", error)
            })?;
            let name = required_field(&self.backend, index, "name", device.name())?;
            let stable_id = required_field(&self.backend, index, "uuid", device.uuid())?;
            let memory = required_field(&self.backend, index, "memory", device.memory_info())?;
            let capability = required_field(
                &self.backend,
                index,
                "compute_capability",
                device.cuda_compute_capability(),
            )?;
            let cores = required_field(&self.backend, index, "cores", device.num_cores())?;
            let utilization = device.utilization_rates().ok();
            let temperature = device.temperature(TemperatureSensor::Gpu).ok();
            let busy = match device.running_compute_processes() {
                Ok(processes) if processes.is_empty() => BusyState::Idle,
                Ok(processes) => BusyState::Busy {
                    process_count: processes.len(),
                },
                Err(error) => BusyState::Unknown {
                    reason: error.to_string(),
                },
            };
            devices.push(AcceleratorDevice {
                backend: self.backend.clone(),
                vendor: "NVIDIA".to_owned(),
                host_index: index,
                device_index: index,
                device_chip_index: 0,
                name: name.clone(),
                stable_id,
                driver_version: Some(self.driver_version.clone()),
                runtime_version: Some(self.runtime_version.clone()),
                arch_family: infer_nvidia_arch(&name).map(str::to_owned),
                compute_capability: Some(format!("{}.{}", capability.major, capability.minor)),
                core_total: Some(u64::from(cores)),
                core_utilization_rate: utilization.as_ref().map(|value| f64::from(value.gpu)),
                memory_total: Some(memory.total),
                memory_used: Some(memory.used),
                temperature: temperature.map(f64::from),
                busy,
                container_device_paths: Vec::new(),
            });
        }
        Ok(devices)
    }
}

fn required_field<T>(
    backend: &AcceleratorBackend,
    index: u32,
    field: &'static str,
    result: Result<T, nvml_wrapper::error::NvmlError>,
) -> Result<T, AcceleratorError> {
    result.map_err(|error| AcceleratorError::device_field(backend, index, field, error))
}

fn format_cuda_version(value: i32) -> String {
    let major = value / 1000;
    let minor = value % 1000 / 10;
    format!("{major}.{minor}")
}

fn infer_nvidia_arch(name: &str) -> Option<&'static str> {
    if name.contains("A100") || name.contains("A30") || name.contains("A10") {
        Some("Ampere")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuda_version_and_architecture_formatting_are_stable() {
        assert_eq!(format_cuda_version(13_000), "13.0");
        assert_eq!(infer_nvidia_arch("NVIDIA A100 80GB PCIe"), Some("Ampere"));
        assert_eq!(infer_nvidia_arch("NVIDIA H100 80GB HBM3"), None);
    }

    #[test]
    fn container_injection_preserves_the_nvidia_device_request() {
        let plan = NvidiaContainerInjector::new()
            .plan(&[AcceleratorSelection {
                backend: AcceleratorBackend::cuda(),
                host_index: 0,
                stable_id: "GPU-example".to_owned(),
            }])
            .expect("NVIDIA injection");

        assert_eq!(plan.device_requests.len(), 1);
        assert_eq!(plan.device_requests[0].driver, "nvidia");
        assert_eq!(plan.device_requests[0].device_ids, ["GPU-example"]);
        assert_eq!(plan.device_requests[0].capabilities, [["gpu"]]);
        assert!(plan.device_mappings.is_empty());
        assert!(plan.environment.is_empty());
        assert!(plan.mounts.is_empty());
        assert!(plan.runtime.is_none());
    }
}
