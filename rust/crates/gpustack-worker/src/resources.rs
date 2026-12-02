//! Typed host and accelerator resource collection.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::thread;

use gpustack_client::types::{
    CpuInfo, GpuCoreInfo, GpuDeviceInfo, KernelInfo, MemoryInfo, MountPointInfo,
    OperatingSystemInfo, SwapInfo, UptimeInfo, WorkerResourceStatus,
};
use serde::Serialize;
use sysinfo::{Disks, System};
use thiserror::Error;

use crate::accelerator::{
    AcceleratorDevice, AcceleratorError, AcceleratorInventory, AcceleratorRegistry,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CollectedResources {
    pub machine_id: Option<String>,
    pub status: WorkerResourceStatus,
}

pub trait SystemProbe: Send {
    fn collect_system(&mut self) -> Result<SystemResources, ResourceError>;
}

pub trait GpuProbe: Send + Sync {
    fn collect_gpus(&self) -> Result<Vec<GpuDeviceInfo>, ResourceError>;
}

pub struct AcceleratorGpuProbe {
    inventory: Arc<dyn AcceleratorInventory>,
}

impl AcceleratorGpuProbe {
    pub fn new<I>(inventory: Arc<I>) -> Self
    where
        I: AcceleratorInventory + 'static,
    {
        Self { inventory }
    }
}

impl GpuProbe for AcceleratorGpuProbe {
    fn collect_gpus(&self) -> Result<Vec<GpuDeviceInfo>, ResourceError> {
        let snapshot = self.inventory.snapshot()?;
        Ok(snapshot.devices.iter().map(to_gpu_device_info).collect())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SystemResources {
    pub machine_id: Option<String>,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub swap: SwapInfo,
    pub filesystem: Vec<MountPointInfo>,
    pub os: OperatingSystemInfo,
    pub kernel: KernelInfo,
    pub uptime: UptimeInfo,
}

pub struct ResourceCollector<S, G> {
    system: S,
    gpu: G,
}

impl<S, G> ResourceCollector<S, G>
where
    S: SystemProbe,
    G: GpuProbe,
{
    pub fn new(system: S, gpu: G) -> Self {
        Self { system, gpu }
    }

    pub fn collect(&mut self) -> Result<CollectedResources, ResourceError> {
        let system = self.system.collect_system()?;
        let gpu_devices = self.gpu.collect_gpus()?;
        if gpu_devices.is_empty() {
            return Err(ResourceError::NoGpu);
        }
        Ok(CollectedResources {
            machine_id: system.machine_id,
            status: WorkerResourceStatus {
                cpu: Some(system.cpu),
                filesystem: Some(system.filesystem),
                gpu_devices: Some(gpu_devices),
                kernel: Some(system.kernel),
                memory: Some(system.memory),
                os: Some(system.os),
                rpc_servers: None,
                swap: Some(system.swap),
                uptime: Some(system.uptime),
            },
        })
    }
}

pub struct SysinfoProbe {
    system: System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FilesystemSpace {
    total: u64,
    used: u64,
    free: u64,
    available: u64,
}

impl SysinfoProbe {
    pub fn new() -> Self {
        let mut system = System::new_all();
        // CPU usage is a delta. The second refresh must happen after sysinfo's
        // documented minimum interval or the first published sample is stale.
        thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        system.refresh_cpu_usage();
        Self { system }
    }
}

impl Default for SysinfoProbe {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemProbe for SysinfoProbe {
    fn collect_system(&mut self) -> Result<SystemResources, ResourceError> {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        let total_memory = self.system.total_memory();
        let used_memory = self.system.used_memory();
        let total_swap = self.system.total_swap();
        let used_swap = self.system.used_swap();
        let disks = Disks::new_with_refreshed_list();
        let filesystem = disks
            .list()
            .iter()
            .map(|disk| {
                let space = filesystem_space(
                    disk.mount_point(),
                    disk.total_space(),
                    disk.available_space(),
                );
                MountPointInfo {
                    name: disk.name().to_string_lossy().into_owned(),
                    mount_point: disk.mount_point().to_string_lossy().into_owned(),
                    mount_from: disk.name().to_string_lossy().into_owned(),
                    total: space.total,
                    used: space.used,
                    free: space.free,
                    available: space.available,
                }
            })
            .collect();
        let uptime = System::uptime();
        let boot_time = System::boot_time();
        Ok(SystemResources {
            machine_id: read_trimmed(Path::new("/etc/machine-id")),
            cpu: CpuInfo {
                total: Some(self.system.cpus().len() as u64),
                utilization_rate: Some(f64::from(self.system.global_cpu_usage())),
            },
            memory: MemoryInfo {
                allocated: None,
                is_unified_memory: false,
                total: Some(total_memory),
                used: Some(used_memory),
                utilization_rate: percentage(used_memory, total_memory),
            },
            swap: SwapInfo {
                total: Some(total_swap),
                used: Some(used_swap),
                utilization_rate: percentage(used_swap, total_swap),
            },
            filesystem,
            os: OperatingSystemInfo {
                name: System::name().unwrap_or_else(|| "Unknown".to_owned()),
                version: System::long_os_version().unwrap_or_else(|| "Unknown".to_owned()),
            },
            kernel: KernelInfo {
                architecture: System::cpu_arch(),
                name: "Linux".to_owned(),
                release: System::kernel_version().unwrap_or_else(|| "Unknown".to_owned()),
                version: read_trimmed(Path::new("/proc/version"))
                    .unwrap_or_else(|| "Unknown".to_owned()),
            },
            uptime: UptimeInfo {
                boot_time: unix_seconds_to_rfc3339(boot_time),
                uptime: uptime as f64,
            },
        })
    }
}

#[cfg(unix)]
fn filesystem_space(mount_point: &Path, total: u64, available: u64) -> FilesystemSpace {
    rustix::fs::statvfs(mount_point)
        .ok()
        .and_then(|stats| {
            let block_size = if stats.f_frsize == 0 {
                stats.f_bsize
            } else {
                stats.f_frsize
            };
            (block_size != 0).then(|| {
                filesystem_space_from_blocks(
                    stats.f_blocks,
                    stats.f_bfree,
                    stats.f_bavail,
                    block_size,
                )
            })
        })
        .unwrap_or_else(|| filesystem_space_fallback(total, available))
}

#[cfg(not(unix))]
fn filesystem_space(_mount_point: &Path, total: u64, available: u64) -> FilesystemSpace {
    filesystem_space_fallback(total, available)
}

fn filesystem_space_from_blocks(
    blocks: u64,
    blocks_free: u64,
    blocks_available: u64,
    block_size: u64,
) -> FilesystemSpace {
    // Fastfetch distinguishes all free blocks from blocks available to an
    // unprivileged process, and derives used space from the former.
    let total = blocks.saturating_mul(block_size);
    let free = blocks_free.saturating_mul(block_size);
    let available = blocks_available.saturating_mul(block_size);
    FilesystemSpace {
        total,
        used: total.saturating_sub(free),
        free,
        available,
    }
}

fn filesystem_space_fallback(total: u64, available: u64) -> FilesystemSpace {
    FilesystemSpace {
        total,
        used: total.saturating_sub(available),
        free: available,
        available,
    }
}

/// Collects the current accelerator inventory for the explicit diagnostic CLI command.
pub fn collect_gpu_inventory() -> Result<Vec<GpuDeviceInfo>, ResourceError> {
    let registry = Arc::new(AcceleratorRegistry::system()?);
    AcceleratorGpuProbe::new(registry).collect_gpus()
}

fn to_gpu_device_info(device: &AcceleratorDevice) -> GpuDeviceInfo {
    let core = (device.core_total.is_some() || device.core_utilization_rate.is_some()).then_some({
        GpuCoreInfo {
            total: device.core_total,
            utilization_rate: device.core_utilization_rate,
        }
    });
    let memory =
        (device.memory_total.is_some() || device.memory_used.is_some()).then(|| MemoryInfo {
            allocated: None,
            is_unified_memory: false,
            total: device.memory_total,
            used: device.memory_used,
            utilization_rate: device
                .memory_used
                .zip(device.memory_total)
                .and_then(|(used, total)| percentage(used, total)),
        });
    GpuDeviceInfo {
        vendor: Some(device.vendor.clone()),
        device_type: Some(device.backend.as_str().to_owned()),
        index: Some(device.host_index),
        device_index: device.device_index,
        device_chip_index: device.device_chip_index,
        arch_family: device.arch_family.clone(),
        name: device.name.clone(),
        uuid: Some(device.stable_id.clone()),
        driver_version: device.driver_version.clone(),
        runtime_version: device.runtime_version.clone(),
        compute_capability: device.compute_capability.clone(),
        core,
        memory,
        temperature: device.temperature,
        network: None,
    }
}

fn percentage(used: u64, total: u64) -> Option<f64> {
    (total != 0).then(|| used as f64 * 100.0 / total as f64)
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub(crate) fn unix_seconds_to_rfc3339(seconds: u64) -> String {
    let days = seconds / 86_400;
    let seconds_of_day = seconds % 86_400;
    // Civil date conversion avoids another time dependency in the collector.
    // The algorithm operates on days since the Unix epoch and is valid for the
    // positive timestamps returned by Linux boot_time.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    let hour = seconds_of_day / 3_600;
    let minute = seconds_of_day % 3_600 / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[derive(Debug, Error)]
pub enum ResourceError {
    #[error(transparent)]
    Accelerator(#[from] AcceleratorError),
    #[error("accelerator inventory returned no devices")]
    NoGpu,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accelerator::{AcceleratorBackend, AcceleratorSnapshot, BusyState};

    struct FakeSystem;

    impl SystemProbe for FakeSystem {
        fn collect_system(&mut self) -> Result<SystemResources, ResourceError> {
            Ok(SystemResources {
                machine_id: Some("contract-machine-id".to_owned()),
                cpu: CpuInfo {
                    total: Some(96),
                    utilization_rate: Some(0.2),
                },
                memory: MemoryInfo {
                    allocated: None,
                    is_unified_memory: false,
                    total: Some(809_601_908_736),
                    used: Some(22_264_052_408),
                    utilization_rate: Some(2.75),
                },
                swap: SwapInfo {
                    total: Some(8_589_934_592),
                    used: Some(0),
                    utilization_rate: Some(0.0),
                },
                filesystem: vec![MountPointInfo {
                    name: "contract-home-volume".to_owned(),
                    mount_point: "/home".to_owned(),
                    mount_from: "/dev/mapper/contract-home".to_owned(),
                    total: 15_393_162_788_864,
                    used: 8_573_157_376_000,
                    free: 6_819_997_067_264,
                    available: 6_819_997_067_264,
                }],
                os: OperatingSystemInfo {
                    name: "Ubuntu".to_owned(),
                    version: "24.04.4 LTS".to_owned(),
                },
                kernel: KernelInfo {
                    architecture: "x86_64".to_owned(),
                    name: "Linux".to_owned(),
                    release: "6.8.0-147-generic".to_owned(),
                    version: "contract".to_owned(),
                },
                uptime: UptimeInfo {
                    boot_time: "2026-10-20T04:20:00Z".to_owned(),
                    uptime: 86_400.0,
                },
            })
        }
    }

    struct FakeGpu(Vec<GpuDeviceInfo>);

    impl GpuProbe for FakeGpu {
        fn collect_gpus(&self) -> Result<Vec<GpuDeviceInfo>, ResourceError> {
            Ok(self.0.clone())
        }
    }

    struct FakeInventory(AcceleratorSnapshot);

    impl AcceleratorInventory for FakeInventory {
        fn snapshot(&self) -> Result<AcceleratorSnapshot, AcceleratorError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn fake_collectors_match_the_frozen_status_fixture() {
        let fixture: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/server-v2.2.3/worker-status-resource.request.json"
        ))
        .expect("resource status fixture");
        let gpus: Vec<GpuDeviceInfo> =
            serde_json::from_value(fixture["status"]["gpu_devices"].clone())
                .expect("typed GPU fixture");
        let expected: WorkerResourceStatus =
            serde_json::from_value(fixture["status"].clone()).expect("typed resource fixture");
        let mut collector = ResourceCollector::new(FakeSystem, FakeGpu(gpus));

        let collected = collector.collect().expect("collect fake resources");

        assert_eq!(collected.machine_id.as_deref(), Some("contract-machine-id"));
        assert_eq!(collected.status, expected);
    }

    #[test]
    fn missing_gpu_fails_closed() {
        let mut collector = ResourceCollector::new(FakeSystem, FakeGpu(Vec::new()));

        assert!(matches!(collector.collect(), Err(ResourceError::NoGpu)));
    }

    #[test]
    fn accelerator_snapshot_preserves_the_frozen_nvidia_wire_shape() {
        let fixture: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/server-v2.2.3/worker-status-resource.request.json"
        ))
        .expect("resource status fixture");
        let mut expected: Vec<GpuDeviceInfo> =
            serde_json::from_value(fixture["status"]["gpu_devices"].clone())
                .expect("typed GPU fixture");
        expected.truncate(1);
        let expected_device = expected[0].clone();
        let expected_core = expected_device.core.as_ref().expect("GPU core fixture");
        let expected_memory = expected_device.memory.as_ref().expect("GPU memory fixture");
        let inventory = Arc::new(FakeInventory(AcceleratorSnapshot {
            devices: vec![AcceleratorDevice {
                backend: AcceleratorBackend::new(
                    expected_device
                        .device_type
                        .clone()
                        .expect("GPU backend fixture"),
                )
                .expect("GPU backend"),
                vendor: expected_device.vendor.clone().expect("GPU vendor fixture"),
                host_index: expected_device.index.expect("GPU index fixture"),
                device_index: expected_device.device_index,
                device_chip_index: expected_device.device_chip_index,
                name: expected_device.name.clone(),
                stable_id: expected_device.uuid.clone().expect("GPU UUID fixture"),
                driver_version: expected_device.driver_version.clone(),
                runtime_version: expected_device.runtime_version.clone(),
                arch_family: expected_device.arch_family.clone(),
                compute_capability: expected_device.compute_capability.clone(),
                core_total: expected_core.total,
                core_utilization_rate: expected_core.utilization_rate,
                memory_total: expected_memory.total,
                memory_used: expected_memory.used,
                temperature: expected_device.temperature,
                busy: BusyState::Unknown {
                    reason: "not needed for resource reporting".to_owned(),
                },
                container_device_paths: Vec::new(),
            }],
        }));

        let actual = AcceleratorGpuProbe::new(inventory)
            .collect_gpus()
            .expect("mapped GPU inventory");

        assert_eq!(actual, expected);
    }

    #[test]
    fn timestamp_formatting_is_stable() {
        assert_eq!(unix_seconds_to_rfc3339(0), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn filesystem_space_distinguishes_free_from_available() {
        let space = filesystem_space_from_blocks(100, 40, 25, 4096);

        assert_eq!(space.total, 409_600);
        assert_eq!(space.used, 245_760);
        assert_eq!(space.free, 163_840);
        assert_eq!(space.available, 102_400);
    }

    #[test]
    fn filesystem_space_fallback_preserves_sysinfo_semantics() {
        let space = filesystem_space_fallback(100, 25);

        assert_eq!(space.total, 100);
        assert_eq!(space.used, 75);
        assert_eq!(space.free, 25);
        assert_eq!(space.available, 25);
    }
}
