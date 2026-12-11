use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(unix)]
use std::os::unix::fs::FileTypeExt;

use gpustack_accelerator_smi::{Hsa, HsaAgent, RocmSmi};
use gpustack_runtime::docker::{BindMountSpec, ContainerDeviceMapping};

use super::{
    AcceleratorBackend, AcceleratorDevice, AcceleratorError, AcceleratorInventory,
    AcceleratorProvider, AcceleratorSelection, BusyState, ContainerInjectionPlan,
    ContainerInjector,
};

const DEFAULT_LIBRARY_PATHS: &[&str] = &[
    "/opt/hyhal/lib/librocm_smi64.so",
    "/opt/dtk/.hyhal/rocm_smi/lib/librocm_smi64.so",
    "/opt/dtk/rocm_smi/lib/librocm_smi64.so",
];
const DEFAULT_HSA_LIBRARY_DIRS: &[&str] = &[
    "/usr/local/hyhal/lib",
    "/opt/hyhal/lib",
    "/opt/dtk/lib",
    "/opt/dtk/lib64",
];
const COMMON_DEVICE_PATHS: &[&str] = &["/dev/kfd", "/dev/mkfd"];
const HYGON_VISIBLE_DEVICES: &str = "HYGON_VISIBLE_DEVICES";
const VLLM_DCU_BF16: &str = "VLLM_DCU_BF16";
const VLLM_ROCM_USE_SKINNY_GEMM: &str = "VLLM_ROCM_USE_SKINNY_GEMM";
const Z100_GRAPHICS_VERSION: &str = "gfx906";
const HYGON_DRIVER_HOST_PATH: &str = "/usr/local/hyhal";
const HYGON_DRIVER_CONTAINER_PATH: &str = "/opt/hyhal";

trait HostPathValidator: Send + Sync {
    fn validate_device_node(&self, path: &Path) -> Result<(), AcceleratorError>;
    fn validate_directory(&self, path: &Path) -> Result<(), AcceleratorError>;
}

struct SystemHostPathValidator;

impl HostPathValidator for SystemHostPathValidator {
    fn validate_device_node(&self, path: &Path) -> Result<(), AcceleratorError> {
        let metadata = fs::metadata(path).map_err(|error| {
            AcceleratorError::InvalidSelection(format!(
                "required Hygon device node {} is unavailable: {error}",
                path.display()
            ))
        })?;
        #[cfg(unix)]
        if !metadata.file_type().is_char_device() {
            return Err(AcceleratorError::InvalidSelection(format!(
                "required Hygon device node {} is not a character device",
                path.display()
            )));
        }
        Ok(())
    }

    fn validate_directory(&self, path: &Path) -> Result<(), AcceleratorError> {
        let metadata = fs::metadata(path).map_err(|error| {
            AcceleratorError::InvalidSelection(format!(
                "required Hygon driver directory {} is unavailable: {error}",
                path.display()
            ))
        })?;
        if !metadata.is_dir() {
            return Err(AcceleratorError::InvalidSelection(format!(
                "required Hygon driver directory {} is not a directory",
                path.display()
            )));
        }
        Ok(())
    }
}

pub struct HygonContainerInjector {
    backend: AcceleratorBackend,
    inventory: Arc<dyn AcceleratorInventory>,
    validator: Arc<dyn HostPathValidator>,
}

impl HygonContainerInjector {
    #[must_use]
    pub fn new(inventory: Arc<dyn AcceleratorInventory>) -> Self {
        Self {
            backend: AcceleratorBackend::new(AcceleratorBackend::DTK)
                .expect("the built-in DTK backend is valid"),
            inventory,
            validator: Arc::new(SystemHostPathValidator),
        }
    }

    #[cfg(test)]
    fn with_validator(
        inventory: Arc<dyn AcceleratorInventory>,
        validator: Arc<dyn HostPathValidator>,
    ) -> Self {
        Self {
            backend: AcceleratorBackend::new(AcceleratorBackend::DTK)
                .expect("the built-in DTK backend is valid"),
            inventory,
            validator,
        }
    }
}

impl ContainerInjector for HygonContainerInjector {
    fn backend(&self) -> &AcceleratorBackend {
        &self.backend
    }

    fn plan(
        &self,
        selections: &[AcceleratorSelection],
    ) -> Result<ContainerInjectionPlan, AcceleratorError> {
        let [selection] = selections else {
            return Err(AcceleratorError::InvalidSelection(
                "Hygon injection currently requires exactly one DCU".to_owned(),
            ));
        };
        if selection.backend != self.backend {
            return Err(AcceleratorError::InvalidSelection(
                "Hygon injection requires a DTK accelerator".to_owned(),
            ));
        }

        let snapshot = self.inventory.snapshot()?;
        let mut matches = snapshot.devices.into_iter().filter(|device| {
            device.backend == selection.backend
                && device.host_index == selection.host_index
                && device.stable_id == selection.stable_id
        });
        let device = matches.next().ok_or_else(|| {
            AcceleratorError::InvalidSelection(format!(
                "Hygon accelerator {}:{} with stable ID {} is not present in the live inventory",
                selection.backend, selection.host_index, selection.stable_id
            ))
        })?;
        if matches.next().is_some() {
            return Err(AcceleratorError::InvalidSelection(format!(
                "Hygon accelerator {}:{} has an ambiguous live identity",
                selection.backend, selection.host_index
            )));
        }

        let card = unique_drm_path(&device.container_device_paths, "card")?;
        let render = unique_drm_path(&device.container_device_paths, "renderD")?;
        let mut paths: Vec<PathBuf> = COMMON_DEVICE_PATHS.iter().map(PathBuf::from).collect();
        paths.extend([card, render]);
        let mut unique_paths = BTreeSet::new();
        for path in &paths {
            if !unique_paths.insert(path.clone()) {
                return Err(AcceleratorError::InvalidSelection(format!(
                    "Hygon injection repeats device node {}",
                    path.display()
                )));
            }
            self.validator.validate_device_node(path)?;
        }
        let driver_host_path = PathBuf::from(HYGON_DRIVER_HOST_PATH);
        self.validator.validate_directory(&driver_host_path)?;
        let mut environment =
            BTreeMap::from([(HYGON_VISIBLE_DEVICES.to_owned(), "void".to_owned())]);
        if device.compute_capability.as_deref() == Some(Z100_GRAPHICS_VERSION) {
            // The audited gfx906 runtime preserves BF16 and avoids the skinny GEMM
            // implementation that only targets newer ROCm architectures.
            environment.insert(VLLM_DCU_BF16.to_owned(), "1".to_owned());
            environment.insert(VLLM_ROCM_USE_SKINNY_GEMM.to_owned(), "0".to_owned());
        }

        Ok(ContainerInjectionPlan {
            device_mappings: paths
                .into_iter()
                .map(|path| ContainerDeviceMapping {
                    path_on_host: path.clone(),
                    path_in_container: path,
                    cgroup_permissions: "rwm".to_owned(),
                })
                .collect(),
            environment,
            mounts: vec![BindMountSpec {
                source: driver_host_path,
                target: PathBuf::from(HYGON_DRIVER_CONTAINER_PATH),
                read_only: true,
            }],
            security_options: vec!["seccomp=unconfined".to_owned(), "label=disable".to_owned()],
            ..ContainerInjectionPlan::default()
        })
    }
}

fn unique_drm_path(paths: &[PathBuf], prefix: &str) -> Result<PathBuf, AcceleratorError> {
    let expected_parent = Path::new("/dev/dri");
    let mut matches = paths.iter().filter(|path| {
        path.parent() == Some(expected_parent)
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_prefix(prefix))
                .is_some_and(|suffix| {
                    !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
                })
    });
    let path = matches.next().cloned().ok_or_else(|| {
        AcceleratorError::InvalidSelection(format!("Hygon device is missing a {prefix} DRM node"))
    })?;
    if matches.next().is_some() {
        return Err(AcceleratorError::InvalidSelection(format!(
            "Hygon device has more than one {prefix} DRM node"
        )));
    }
    Ok(path)
}

pub struct HygonProvider {
    backend: AcceleratorBackend,
    smi: RocmSmi,
    hsa: Option<Hsa>,
    driver_version: Option<String>,
    runtime_version: Option<String>,
    sysfs_root: PathBuf,
}

impl HygonProvider {
    pub fn discover() -> Result<Option<Self>, AcceleratorError> {
        let Some(path) = discover_library_path() else {
            return Ok(None);
        };
        Self::from_path(&path).map(Some)
    }

    fn from_path(path: &Path) -> Result<Self, AcceleratorError> {
        let backend = AcceleratorBackend::new(AcceleratorBackend::DTK)?;
        let smi =
            RocmSmi::open(path).map_err(|error| AcceleratorError::provider(&backend, error))?;
        let hsa = discover_hsa_library_path(path).and_then(|path| Hsa::open(&path).ok());
        Ok(Self {
            backend,
            smi,
            hsa,
            driver_version: read_first_trimmed(&[
                Path::new("/sys/module/hycu/version"),
                Path::new("/sys/module/hydcu/version"),
            ]),
            runtime_version: read_runtime_version(),
            sysfs_root: PathBuf::from("/sys/bus/pci/devices"),
        })
    }
}

impl AcceleratorProvider for HygonProvider {
    fn backend(&self) -> &AcceleratorBackend {
        &self.backend
    }

    fn snapshot(&self) -> Result<Vec<AcceleratorDevice>, AcceleratorError> {
        let snapshot = self
            .smi
            .snapshot()
            .map_err(|error| AcceleratorError::provider(&self.backend, error))?;
        // The Python compatibility path prefers the HSA agent architecture and
        // only falls back to ROCm SMI. Some Hygon drivers expose Z100L as gfx906
        // through HSA but return the incompatible numeric alias 916 through SMI.
        let hsa_agents = self
            .hsa
            .as_ref()
            .and_then(|hsa| hsa.agents().ok())
            .unwrap_or_default();
        snapshot
            .devices
            .into_iter()
            .map(|device| {
                let bdf = format_bdf(device.bdf_id);
                let card_index = drm_index(&self.sysfs_root, &bdf, "card");
                let render_index = drm_index(&self.sysfs_root, &bdf, "renderD");
                let mut container_device_paths = Vec::new();
                if let Some(index) = card_index {
                    container_device_paths.push(PathBuf::from(format!("/dev/dri/card{index}")));
                }
                if let Some(index) = render_index {
                    container_device_paths.push(PathBuf::from(format!("/dev/dri/renderD{index}")));
                }
                let busy = match device.process_count {
                    Some(0) => BusyState::Idle,
                    Some(process_count) => BusyState::Busy { process_count },
                    None => BusyState::Unknown {
                        reason: snapshot.process_error.clone().unwrap_or_else(|| {
                            "ROCm SMI did not return per-device process information".to_owned()
                        }),
                    },
                };
                Ok(AcceleratorDevice {
                    backend: self.backend.clone(),
                    vendor: "hygon".to_owned(),
                    host_index: device.index,
                    device_index: card_index.unwrap_or(device.index),
                    device_chip_index: 0,
                    name: device.name,
                    stable_id: format!("GPU-{:x}", device.unique_id),
                    driver_version: self.driver_version.clone(),
                    runtime_version: self.runtime_version.clone(),
                    arch_family: None,
                    compute_capability: preferred_compute_capability(
                        device.bdf_id,
                        &format!("GPU-{:x}", device.unique_id),
                        device.graphics_version,
                        &hsa_agents,
                    ),
                    core_total: device.compute_units.map(u64::from),
                    core_utilization_rate: device.utilization_percent.map(f64::from),
                    memory_total: Some(device.memory_total),
                    memory_used: Some(device.memory_used),
                    temperature: device.temperature_celsius,
                    busy,
                    container_device_paths,
                })
            })
            .collect()
    }
}

fn discover_library_path() -> Option<PathBuf> {
    env::var_os("ROCM_SMI_LIB_PATH")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_dir() {
                path.join("librocm_smi64.so")
            } else {
                path
            }
        })
        .filter(|path| path.is_file())
        .or_else(|| {
            DEFAULT_LIBRARY_PATHS
                .iter()
                .map(PathBuf::from)
                .find(|path| path.is_file())
        })
}

fn discover_hsa_library_path(smi_path: &Path) -> Option<PathBuf> {
    env::var_os("HSA_RUNTIME_LIB_PATH")
        .map(PathBuf::from)
        .and_then(|path| {
            if path.is_dir() {
                find_versioned_library(&path, "libhsa-runtime64.so")
            } else {
                path.is_file().then_some(path)
            }
        })
        .or_else(|| {
            smi_path
                .parent()
                .and_then(|path| find_versioned_library(path, "libhsa-runtime64.so"))
        })
        .or_else(|| {
            DEFAULT_HSA_LIBRARY_DIRS
                .iter()
                .find_map(|path| find_versioned_library(Path::new(path), "libhsa-runtime64.so"))
        })
}

fn find_versioned_library(directory: &Path, base_name: &str) -> Option<PathBuf> {
    let exact = directory.join(base_name);
    if exact.is_file() {
        return Some(exact);
    }
    let mut candidates: Vec<PathBuf> = fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(&format!("{base_name}.")))
        })
        .collect();
    candidates.sort();
    candidates.into_iter().next()
}

fn preferred_compute_capability(
    bdf_id: u64,
    stable_id: &str,
    smi_graphics_version: Option<u64>,
    hsa_agents: &[HsaAgent],
) -> Option<String> {
    hsa_agents
        .iter()
        .find(|agent| agent.bdf_id == Some(bdf_id))
        .or_else(|| hsa_agents.iter().find(|agent| agent.uuid == stable_id))
        .map(|agent| agent.name.trim())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .or_else(|| smi_graphics_version.map(format_graphics_version))
}

fn read_runtime_version() -> Option<String> {
    read_first_trimmed(&[
        Path::new("/opt/hyhal/.info/version"),
        Path::new("/opt/dtk/.info/version"),
        Path::new("/opt/dtk/.info/version-rocm"),
    ])
    .and_then(|version| brief_version(&version))
}

fn read_first_trimmed(paths: &[&Path]) -> Option<String> {
    paths.iter().find_map(|path| {
        fs::read_to_string(path)
            .ok()
            .and_then(|value| value.lines().next().map(str::trim).map(str::to_owned))
            .filter(|value| !value.is_empty())
    })
}

fn brief_version(value: &str) -> Option<String> {
    let token = value.split_whitespace().next()?;
    let mut parts = token.split('.');
    let major = parts.next()?;
    let minor = parts.next()?;
    (!major.is_empty() && !minor.is_empty()).then(|| format!("{major}.{minor}"))
}

fn format_bdf(value: u64) -> String {
    let domain = value >> 32;
    let bus = value >> 8 & 0xff;
    let device = value >> 3 & 0x1f;
    let function = value & 0x7;
    format!("{domain:04x}:{bus:02x}:{device:02x}.{function:x}")
}

fn drm_index(sysfs_root: &Path, bdf: &str, prefix: &str) -> Option<u32> {
    fs::read_dir(sysfs_root.join(bdf).join("drm"))
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .find_map(|name| name.strip_prefix(prefix)?.parse().ok())
}

fn format_graphics_version(value: u64) -> String {
    if value < 2_000 {
        format!("gfx{value}")
    } else {
        format!("gfx{value:x}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accelerator::AcceleratorSnapshot;

    struct FakeInventory {
        snapshot: AcceleratorSnapshot,
    }

    impl AcceleratorInventory for FakeInventory {
        fn snapshot(&self) -> Result<AcceleratorSnapshot, AcceleratorError> {
            Ok(self.snapshot.clone())
        }
    }

    struct FakeHostPathValidator {
        missing: Option<PathBuf>,
    }

    impl HostPathValidator for FakeHostPathValidator {
        fn validate_device_node(&self, path: &Path) -> Result<(), AcceleratorError> {
            if self.missing.as_deref() == Some(path) {
                return Err(AcceleratorError::InvalidSelection(format!(
                    "required Hygon device node {} is unavailable",
                    path.display()
                )));
            }
            Ok(())
        }

        fn validate_directory(&self, path: &Path) -> Result<(), AcceleratorError> {
            if self.missing.as_deref() == Some(path) {
                return Err(AcceleratorError::InvalidSelection(format!(
                    "required Hygon driver directory {} is unavailable",
                    path.display()
                )));
            }
            Ok(())
        }
    }

    fn device(host_index: u32, stable_id: &str, card: u32, render: u32) -> AcceleratorDevice {
        AcceleratorDevice {
            backend: AcceleratorBackend::new(AcceleratorBackend::DTK).expect("DTK"),
            vendor: "hygon".to_owned(),
            host_index,
            device_index: card,
            device_chip_index: 0,
            name: "ZIFANG".to_owned(),
            stable_id: stable_id.to_owned(),
            driver_version: Some("6.3.31".to_owned()),
            runtime_version: Some("6.3".to_owned()),
            arch_family: None,
            compute_capability: Some("gfx916".to_owned()),
            core_total: Some(60),
            core_utilization_rate: Some(0.0),
            memory_total: Some(64 * 1024 * 1024 * 1024),
            memory_used: Some(0),
            temperature: Some(33.0),
            busy: BusyState::Idle,
            container_device_paths: vec![
                PathBuf::from(format!("/dev/dri/card{card}")),
                PathBuf::from(format!("/dev/dri/renderD{render}")),
            ],
        }
    }

    fn injector(
        devices: Vec<AcceleratorDevice>,
        missing: Option<PathBuf>,
    ) -> HygonContainerInjector {
        HygonContainerInjector::with_validator(
            Arc::new(FakeInventory {
                snapshot: AcceleratorSnapshot { devices },
            }),
            Arc::new(FakeHostPathValidator { missing }),
        )
    }

    fn selection(host_index: u32, stable_id: &str) -> AcceleratorSelection {
        AcceleratorSelection {
            backend: AcceleratorBackend::new(AcceleratorBackend::DTK).expect("DTK"),
            host_index,
            stable_id: stable_id.to_owned(),
        }
    }

    #[test]
    fn host_identity_format_matches_the_upstream_hygon_detector() {
        assert_eq!(format_bdf(0x500), "0000:05:00.0");
        assert_eq!(format_bdf(0x600), "0000:06:00.0");
        assert_eq!(format_graphics_version(916), "gfx916");
        assert_eq!(format_graphics_version(0x24a0), "gfx24a0");
        assert_eq!(
            brief_version("6.3.31-V1.5.4 20260815"),
            Some("6.3".to_owned())
        );
    }

    #[test]
    fn hsa_architecture_precedes_the_rocm_smi_alias() {
        let agents = [HsaAgent {
            name: "gfx906".to_owned(),
            uuid: "GPU-6f0cb08eb50618c1".to_owned(),
            bdf_id: Some(0x500),
        }];

        assert_eq!(
            preferred_compute_capability(0x500, "GPU-6f0cb08eb50618c1", Some(916), &agents),
            Some("gfx906".to_owned())
        );
        assert_eq!(
            preferred_compute_capability(0x600, "GPU-other", Some(916), &agents),
            Some("gfx916".to_owned())
        );
    }

    #[test]
    fn hsa_architecture_can_match_the_stable_uuid_when_bdf_is_unavailable() {
        let agents = [HsaAgent {
            name: "gfx906".to_owned(),
            uuid: "GPU-6f0cb08eb50618c1".to_owned(),
            bdf_id: None,
        }];

        assert_eq!(
            preferred_compute_capability(0x500, "GPU-6f0cb08eb50618c1", Some(916), &agents),
            Some("gfx906".to_owned())
        );
    }

    #[test]
    fn versioned_hsa_library_is_discovered_without_an_unversioned_symlink() {
        let temp = tempfile::tempdir().expect("temporary HSA directory");
        let versioned = temp.path().join("libhsa-runtime64.so.1.11.0");
        fs::write(&versioned, b"fixture").expect("versioned HSA fixture");

        assert_eq!(
            find_versioned_library(temp.path(), "libhsa-runtime64.so"),
            Some(versioned)
        );
    }

    #[test]
    fn drm_index_uses_the_device_specific_sysfs_directory() {
        let temp = tempfile::tempdir().expect("temporary sysfs");
        let drm = temp.path().join("0000:05:00.0/drm");
        fs::create_dir_all(drm.join("card1")).expect("card directory");
        fs::create_dir_all(drm.join("renderD128")).expect("render directory");

        assert_eq!(drm_index(temp.path(), "0000:05:00.0", "card"), Some(1));
        assert_eq!(drm_index(temp.path(), "0000:05:00.0", "renderD"), Some(128));
    }

    #[test]
    fn container_injection_maps_only_the_selected_dcu() {
        let injector = injector(
            vec![
                device(0, "GPU-6f0cb08eb50618c1", 1, 128),
                device(1, "GPU-6f8750a19eee21e1", 2, 129),
            ],
            None,
        );

        let plan = injector
            .plan(&[selection(0, "GPU-6f0cb08eb50618c1")])
            .expect("Hygon injection");

        let paths: Vec<_> = plan
            .device_mappings
            .iter()
            .map(|mapping| mapping.path_on_host.as_path())
            .collect();
        assert_eq!(
            paths,
            [
                Path::new("/dev/kfd"),
                Path::new("/dev/mkfd"),
                Path::new("/dev/dri/card1"),
                Path::new("/dev/dri/renderD128"),
            ]
        );
        assert!(!paths.contains(&Path::new("/dev/dri/card2")));
        assert!(!paths.contains(&Path::new("/dev/dri/renderD129")));
        assert!(
            plan.device_mappings
                .iter()
                .all(|mapping| mapping.cgroup_permissions == "rwm")
        );
        assert_eq!(
            plan.environment
                .get(HYGON_VISIBLE_DEVICES)
                .map(String::as_str),
            Some("void")
        );
        assert!(!plan.environment.contains_key(VLLM_ROCM_USE_SKINNY_GEMM));
        assert!(!plan.environment.contains_key(VLLM_DCU_BF16));
        assert!(plan.device_requests.is_empty());
        assert_eq!(plan.runtime, None);
        assert_eq!(
            plan.mounts,
            [BindMountSpec {
                source: PathBuf::from(HYGON_DRIVER_HOST_PATH),
                target: PathBuf::from(HYGON_DRIVER_CONTAINER_PATH),
                read_only: true,
            }]
        );
        assert_eq!(
            plan.security_options,
            ["seccomp=unconfined", "label=disable"]
        );
    }

    #[test]
    fn z100_injection_applies_the_audited_vllm_environment() {
        let mut z100 = device(0, "GPU-6f0cb08eb50618c1", 1, 128);
        z100.compute_capability = Some(Z100_GRAPHICS_VERSION.to_owned());
        let injector = injector(vec![z100], None);

        let plan = injector
            .plan(&[selection(0, "GPU-6f0cb08eb50618c1")])
            .expect("Z100 injection");

        assert_eq!(
            plan.environment
                .get(VLLM_ROCM_USE_SKINNY_GEMM)
                .map(String::as_str),
            Some("0")
        );
        assert_eq!(
            plan.environment.get(VLLM_DCU_BF16).map(String::as_str),
            Some("1")
        );
    }

    #[test]
    fn container_injection_fails_closed_for_stale_or_incomplete_devices() {
        let complete = device(0, "GPU-6f0cb08eb50618c1", 1, 128);
        let stale = injector(vec![complete.clone()], None);
        assert!(matches!(
            stale.plan(&[selection(0, "GPU-stale")]),
            Err(AcceleratorError::InvalidSelection(_))
        ));

        let mut incomplete = complete.clone();
        incomplete
            .container_device_paths
            .retain(|path| !path.ends_with("renderD128"));
        assert!(matches!(
            injector(vec![incomplete], None).plan(&[selection(0, &complete.stable_id)]),
            Err(AcceleratorError::InvalidSelection(_))
        ));

        assert!(matches!(
            injector(vec![complete.clone()], Some(PathBuf::from("/dev/kfd")))
                .plan(&[selection(0, &complete.stable_id)]),
            Err(AcceleratorError::InvalidSelection(_))
        ));

        assert!(matches!(
            injector(
                vec![complete.clone()],
                Some(PathBuf::from(HYGON_DRIVER_HOST_PATH))
            )
            .plan(&[selection(0, &complete.stable_id)]),
            Err(AcceleratorError::InvalidSelection(_))
        ));
    }

    #[test]
    fn container_injection_rejects_multiple_dcus_until_multicard_is_supported() {
        let injector = injector(
            vec![
                device(0, "GPU-6f0cb08eb50618c1", 1, 128),
                device(1, "GPU-6f8750a19eee21e1", 2, 129),
            ],
            None,
        );

        assert!(matches!(
            injector.plan(&[
                selection(0, "GPU-6f0cb08eb50618c1"),
                selection(1, "GPU-6f8750a19eee21e1"),
            ]),
            Err(AcceleratorError::InvalidSelection(_))
        ));
    }
}
