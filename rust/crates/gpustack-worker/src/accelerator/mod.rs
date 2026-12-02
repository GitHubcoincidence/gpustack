//! Vendor-neutral accelerator discovery and inventory contracts.

mod hygon;
mod nvidia;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use gpustack_runtime::docker::{BindMountSpec, ContainerDeviceMapping, ContainerDeviceRequest};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use hygon::{HygonContainerInjector, HygonProvider};
pub use nvidia::{NvidiaContainerInjector, NvidiaProvider};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AcceleratorBackend(String);

impl AcceleratorBackend {
    pub const CUDA: &'static str = "cuda";
    pub const DTK: &'static str = "dtk";
    pub const CANN: &'static str = "cann";

    pub fn new(value: impl Into<String>) -> Result<Self, AcceleratorError> {
        let value = value.into();
        if value.is_empty()
            || value.trim() != value
            || value.chars().any(char::is_control)
            || value.chars().any(char::is_whitespace)
            || value.bytes().any(|byte| byte.is_ascii_uppercase())
        {
            return Err(AcceleratorError::InvalidBackend(value));
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn cuda() -> Self {
        Self(Self::CUDA.to_owned())
    }

    #[must_use]
    pub fn dtk() -> Self {
        Self(Self::DTK.to_owned())
    }

    #[must_use]
    pub fn cann() -> Self {
        Self(Self::CANN.to_owned())
    }

    #[must_use]
    pub fn is_cuda(&self) -> bool {
        self.as_str() == Self::CUDA
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for AcceleratorBackend {
    fn default() -> Self {
        Self::cuda()
    }
}

impl fmt::Display for AcceleratorBackend {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusyState {
    Idle,
    Busy { process_count: usize },
    Unknown { reason: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct AcceleratorDevice {
    pub backend: AcceleratorBackend,
    pub vendor: String,
    pub host_index: u32,
    pub device_index: u32,
    pub device_chip_index: u32,
    pub name: String,
    pub stable_id: String,
    pub driver_version: Option<String>,
    pub runtime_version: Option<String>,
    pub arch_family: Option<String>,
    pub compute_capability: Option<String>,
    pub core_total: Option<u64>,
    pub core_utilization_rate: Option<f64>,
    pub memory_total: Option<u64>,
    pub memory_used: Option<u64>,
    pub temperature: Option<f64>,
    pub busy: BusyState,
    pub container_device_paths: Vec<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AcceleratorSnapshot {
    pub devices: Vec<AcceleratorDevice>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceleratorSelection {
    pub backend: AcceleratorBackend,
    pub host_index: u32,
    pub stable_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContainerInjectionPlan {
    pub device_requests: Vec<ContainerDeviceRequest>,
    pub device_mappings: Vec<ContainerDeviceMapping>,
    pub environment: BTreeMap<String, String>,
    pub mounts: Vec<BindMountSpec>,
    pub runtime: Option<String>,
    pub security_options: Vec<String>,
}

pub trait AcceleratorInventory: Send + Sync {
    fn snapshot(&self) -> Result<AcceleratorSnapshot, AcceleratorError>;
}

impl<T> AcceleratorInventory for Arc<T>
where
    T: AcceleratorInventory + ?Sized,
{
    fn snapshot(&self) -> Result<AcceleratorSnapshot, AcceleratorError> {
        self.as_ref().snapshot()
    }
}

pub trait AcceleratorProvider: Send + Sync {
    fn backend(&self) -> &AcceleratorBackend;
    fn snapshot(&self) -> Result<Vec<AcceleratorDevice>, AcceleratorError>;
}

pub trait ContainerInjector: Send + Sync {
    fn backend(&self) -> &AcceleratorBackend;
    fn plan(
        &self,
        selections: &[AcceleratorSelection],
    ) -> Result<ContainerInjectionPlan, AcceleratorError>;
}

pub struct ContainerInjectorRegistry {
    injectors: Vec<Arc<dyn ContainerInjector>>,
}

impl ContainerInjectorRegistry {
    pub fn new(injectors: Vec<Arc<dyn ContainerInjector>>) -> Result<Self, AcceleratorError> {
        let mut backends = BTreeSet::new();
        for injector in &injectors {
            if !backends.insert(injector.backend().clone()) {
                return Err(AcceleratorError::DuplicateInjector(
                    injector.backend().clone(),
                ));
            }
        }
        Ok(Self { injectors })
    }

    pub fn nvidia() -> Self {
        Self {
            injectors: vec![Arc::new(NvidiaContainerInjector::new())],
        }
    }

    #[must_use]
    pub fn system(inventory: Arc<dyn AcceleratorInventory>) -> Self {
        Self {
            injectors: vec![
                Arc::new(NvidiaContainerInjector::new()),
                Arc::new(HygonContainerInjector::new(inventory)),
            ],
        }
    }

    pub fn plan(
        &self,
        selections: &[AcceleratorSelection],
    ) -> Result<ContainerInjectionPlan, AcceleratorError> {
        let Some(first) = selections.first() else {
            return Err(AcceleratorError::InvalidSelection(
                "at least one accelerator must be selected".to_owned(),
            ));
        };
        if selections
            .iter()
            .any(|selection| selection.backend != first.backend)
        {
            return Err(AcceleratorError::MixedSelectionBackends);
        }
        let mut ordered = selections.to_vec();
        ordered.sort_by(|left, right| {
            (left.host_index, &left.stable_id).cmp(&(right.host_index, &right.stable_id))
        });
        let mut indexes = BTreeSet::new();
        let mut stable_ids = BTreeSet::new();
        for selection in &ordered {
            if selection.stable_id.trim().is_empty() {
                return Err(AcceleratorError::InvalidSelection(format!(
                    "accelerator {}:{} has an empty stable ID",
                    selection.backend, selection.host_index
                )));
            }
            if !indexes.insert(selection.host_index) {
                return Err(AcceleratorError::InvalidSelection(format!(
                    "accelerator backend {} repeats host index {}",
                    selection.backend, selection.host_index
                )));
            }
            if !stable_ids.insert(selection.stable_id.as_str()) {
                return Err(AcceleratorError::InvalidSelection(format!(
                    "accelerator backend {} repeats stable ID {}",
                    selection.backend, selection.stable_id
                )));
            }
        }
        let injector = self
            .injectors
            .iter()
            .find(|injector| injector.backend() == &first.backend)
            .ok_or_else(|| AcceleratorError::MissingInjector(first.backend.clone()))?;
        injector.plan(&ordered)
    }
}

pub struct AcceleratorRegistry {
    providers: Vec<Arc<dyn AcceleratorProvider>>,
}

impl AcceleratorRegistry {
    pub fn new(providers: Vec<Arc<dyn AcceleratorProvider>>) -> Result<Self, AcceleratorError> {
        let mut backends = BTreeSet::new();
        for provider in &providers {
            if !backends.insert(provider.backend().clone()) {
                return Err(AcceleratorError::DuplicateProvider(
                    provider.backend().clone(),
                ));
            }
        }
        Ok(Self { providers })
    }

    pub fn nvidia() -> Result<Self, AcceleratorError> {
        Self::new(vec![Arc::new(NvidiaProvider::new()?)])
    }

    pub fn system() -> Result<Self, AcceleratorError> {
        let mut providers: Vec<Arc<dyn AcceleratorProvider>> = Vec::new();
        if let Some(provider) = HygonProvider::discover()? {
            providers.push(Arc::new(provider));
        }
        match NvidiaProvider::new() {
            Ok(provider) => providers.push(Arc::new(provider)),
            Err(error) if providers.is_empty() => return Err(error),
            Err(_) => {}
        }
        Self::new(providers)
    }
}

impl AcceleratorInventory for AcceleratorRegistry {
    fn snapshot(&self) -> Result<AcceleratorSnapshot, AcceleratorError> {
        let mut devices = Vec::new();
        let mut indexes = BTreeSet::new();
        let mut stable_ids = BTreeSet::new();
        for provider in &self.providers {
            let backend = provider.backend();
            for device in provider.snapshot()? {
                if &device.backend != backend {
                    return Err(AcceleratorError::ProviderBackendMismatch {
                        provider: backend.clone(),
                        device: device.backend,
                    });
                }
                validate_device_identity(&device)?;
                if !indexes.insert((device.backend.clone(), device.host_index)) {
                    return Err(AcceleratorError::DuplicateIndex {
                        backend: device.backend,
                        index: device.host_index,
                    });
                }
                if !stable_ids.insert((device.backend.clone(), device.stable_id.clone())) {
                    return Err(AcceleratorError::DuplicateStableId {
                        backend: device.backend,
                        stable_id: device.stable_id,
                    });
                }
                devices.push(device);
            }
        }
        devices.sort_by(|left, right| {
            (&left.backend, left.host_index, &left.stable_id).cmp(&(
                &right.backend,
                right.host_index,
                &right.stable_id,
            ))
        });
        Ok(AcceleratorSnapshot { devices })
    }
}

fn validate_device_identity(device: &AcceleratorDevice) -> Result<(), AcceleratorError> {
    if device.vendor.is_empty()
        || device.vendor.trim() != device.vendor
        || device.name.is_empty()
        || device.name.trim() != device.name
        || device.stable_id.is_empty()
        || device.stable_id.trim() != device.stable_id
    {
        return Err(AcceleratorError::IncompleteIdentity {
            backend: device.backend.clone(),
            index: device.host_index,
        });
    }
    Ok(())
}

#[derive(Debug, Error)]
pub enum AcceleratorError {
    #[error("invalid accelerator backend: {0:?}")]
    InvalidBackend(String),
    #[error("accelerator provider for backend {0} is registered more than once")]
    DuplicateProvider(AcceleratorBackend),
    #[error("container injector for backend {0} is registered more than once")]
    DuplicateInjector(AcceleratorBackend),
    #[error("no container injector is registered for backend {0}")]
    MissingInjector(AcceleratorBackend),
    #[error("selected accelerators use more than one backend")]
    MixedSelectionBackends,
    #[error("invalid accelerator selection: {0}")]
    InvalidSelection(String),
    #[error("accelerator provider {provider} returned a device for backend {device}")]
    ProviderBackendMismatch {
        provider: AcceleratorBackend,
        device: AcceleratorBackend,
    },
    #[error("accelerator {backend}:{index} has an incomplete identity")]
    IncompleteIdentity {
        backend: AcceleratorBackend,
        index: u32,
    },
    #[error("accelerator backend {backend} returned duplicate host index {index}")]
    DuplicateIndex {
        backend: AcceleratorBackend,
        index: u32,
    },
    #[error("accelerator backend {backend} returned duplicate stable ID {stable_id}")]
    DuplicateStableId {
        backend: AcceleratorBackend,
        stable_id: String,
    },
    #[error("accelerator provider {backend} failed: {message}")]
    Provider {
        backend: AcceleratorBackend,
        message: String,
    },
    #[error("accelerator {backend}:{index} is missing required field {field}: {message}")]
    DeviceField {
        backend: AcceleratorBackend,
        index: u32,
        field: &'static str,
        message: String,
    },
}

impl AcceleratorError {
    pub(crate) fn provider(backend: &AcceleratorBackend, message: impl fmt::Display) -> Self {
        Self::Provider {
            backend: backend.clone(),
            message: message.to_string(),
        }
    }

    pub(crate) fn device_field(
        backend: &AcceleratorBackend,
        index: u32,
        field: &'static str,
        message: impl fmt::Display,
    ) -> Self {
        Self::DeviceField {
            backend: backend.clone(),
            index,
            field,
            message: message.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeProvider {
        backend: AcceleratorBackend,
        devices: Vec<AcceleratorDevice>,
    }

    impl AcceleratorProvider for FakeProvider {
        fn backend(&self) -> &AcceleratorBackend {
            &self.backend
        }

        fn snapshot(&self) -> Result<Vec<AcceleratorDevice>, AcceleratorError> {
            Ok(self.devices.clone())
        }
    }

    fn device(backend: &str, index: u32, stable_id: &str) -> AcceleratorDevice {
        AcceleratorDevice {
            backend: AcceleratorBackend::new(backend).expect("backend"),
            vendor: "fixture-vendor".to_owned(),
            host_index: index,
            device_index: index,
            device_chip_index: 0,
            name: "fixture-device".to_owned(),
            stable_id: stable_id.to_owned(),
            driver_version: None,
            runtime_version: None,
            arch_family: None,
            compute_capability: None,
            core_total: None,
            core_utilization_rate: None,
            memory_total: Some(1024),
            memory_used: Some(0),
            temperature: None,
            busy: BusyState::Idle,
            container_device_paths: Vec::new(),
        }
    }

    #[test]
    fn backend_identifiers_require_normalized_lowercase() {
        assert!(AcceleratorBackend::new("dtk").is_ok());
        assert!(matches!(
            AcceleratorBackend::new("DTK"),
            Err(AcceleratorError::InvalidBackend(value)) if value == "DTK"
        ));
    }

    #[test]
    fn registry_merges_providers_in_a_stable_order() {
        let dtk = AcceleratorBackend::new(AcceleratorBackend::DTK).expect("DTK");
        let cuda = AcceleratorBackend::cuda();
        let registry = AcceleratorRegistry::new(vec![
            Arc::new(FakeProvider {
                backend: dtk,
                devices: vec![device(AcceleratorBackend::DTK, 0, "DCU-0")],
            }),
            Arc::new(FakeProvider {
                backend: cuda,
                devices: vec![device(AcceleratorBackend::CUDA, 1, "GPU-1")],
            }),
        ])
        .expect("registry");

        let snapshot = registry.snapshot().expect("snapshot");

        assert_eq!(snapshot.devices.len(), 2);
        assert_eq!(
            snapshot.devices[0].backend.as_str(),
            AcceleratorBackend::CUDA
        );
        assert_eq!(
            snapshot.devices[1].backend.as_str(),
            AcceleratorBackend::DTK
        );
    }

    #[test]
    fn registry_rejects_duplicate_provider_backends() {
        let providers: Vec<Arc<dyn AcceleratorProvider>> = vec![
            Arc::new(FakeProvider {
                backend: AcceleratorBackend::cuda(),
                devices: Vec::new(),
            }),
            Arc::new(FakeProvider {
                backend: AcceleratorBackend::cuda(),
                devices: Vec::new(),
            }),
        ];

        assert!(matches!(
            AcceleratorRegistry::new(providers),
            Err(AcceleratorError::DuplicateProvider(_))
        ));
    }

    #[test]
    fn registry_rejects_duplicate_device_identity() {
        let registry = AcceleratorRegistry::new(vec![Arc::new(FakeProvider {
            backend: AcceleratorBackend::cuda(),
            devices: vec![
                device(AcceleratorBackend::CUDA, 0, "GPU-0"),
                device(AcceleratorBackend::CUDA, 0, "GPU-1"),
            ],
        })])
        .expect("registry");

        assert!(matches!(
            registry.snapshot(),
            Err(AcceleratorError::DuplicateIndex { .. })
        ));
    }

    #[test]
    fn injector_registry_rejects_unknown_and_mixed_backends() {
        let registry = ContainerInjectorRegistry::nvidia();
        let dtk = AcceleratorBackend::new(AcceleratorBackend::DTK).expect("DTK");

        assert!(matches!(
            registry.plan(&[AcceleratorSelection {
                backend: dtk.clone(),
                host_index: 0,
                stable_id: "DCU-0".to_owned(),
            }]),
            Err(AcceleratorError::MissingInjector(_))
        ));
        assert!(matches!(
            registry.plan(&[
                AcceleratorSelection {
                    backend: AcceleratorBackend::cuda(),
                    host_index: 0,
                    stable_id: "GPU-0".to_owned(),
                },
                AcceleratorSelection {
                    backend: dtk,
                    host_index: 1,
                    stable_id: "DCU-1".to_owned(),
                },
            ]),
            Err(AcceleratorError::MixedSelectionBackends)
        ));
    }
}
