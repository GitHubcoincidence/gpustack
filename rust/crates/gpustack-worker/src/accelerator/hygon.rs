use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use gpustack_accelerator_smi::RocmSmi;

use super::{
    AcceleratorBackend, AcceleratorDevice, AcceleratorError, AcceleratorProvider, BusyState,
};

const DEFAULT_LIBRARY_PATHS: &[&str] = &[
    "/opt/hyhal/lib/librocm_smi64.so",
    "/opt/dtk/.hyhal/rocm_smi/lib/librocm_smi64.so",
    "/opt/dtk/rocm_smi/lib/librocm_smi64.so",
];

pub struct HygonProvider {
    backend: AcceleratorBackend,
    smi: RocmSmi,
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
        let smi = RocmSmi::open(path)
            .map_err(|error| AcceleratorError::provider(&backend, error))?;
        Ok(Self {
            backend,
            smi,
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
        snapshot
            .devices
            .into_iter()
            .map(|device| {
                let bdf = format_bdf(device.bdf_id);
                let card_index = drm_index(&self.sysfs_root, &bdf, "card")
                    .unwrap_or(device.index);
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
                    device_index: card_index,
                    device_chip_index: 0,
                    name: device.name,
                    stable_id: format!("GPU-{:x}", device.unique_id),
                    driver_version: self.driver_version.clone(),
                    runtime_version: self.runtime_version.clone(),
                    arch_family: None,
                    compute_capability: device.graphics_version.map(format_graphics_version),
                    core_total: device.compute_units.map(u64::from),
                    core_utilization_rate: device.utilization_percent.map(f64::from),
                    memory_total: Some(device.memory_total),
                    memory_used: Some(device.memory_used),
                    temperature: device.temperature_celsius,
                    busy,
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

    #[test]
    fn host_identity_format_matches_the_upstream_hygon_detector() {
        assert_eq!(format_bdf(0x500), "0000:05:00.0");
        assert_eq!(format_bdf(0x600), "0000:06:00.0");
        assert_eq!(format_graphics_version(916), "gfx916");
        assert_eq!(format_graphics_version(0x24a0), "gfx24a0");
        assert_eq!(brief_version("6.3.31-V1.5.4 20260815"), Some("6.3".to_owned()));
    }

    #[test]
    fn drm_index_uses_the_device_specific_sysfs_directory() {
        let temp = tempfile::tempdir().expect("temporary sysfs");
        let drm = temp.path().join("0000:05:00.0/drm");
        fs::create_dir_all(drm.join("card1")).expect("card directory");
        fs::create_dir_all(drm.join("renderD128")).expect("render directory");

        assert_eq!(drm_index(temp.path(), "0000:05:00.0", "card"), Some(1));
        assert_eq!(
            drm_index(temp.path(), "0000:05:00.0", "renderD"),
            Some(128)
        );
    }
}
