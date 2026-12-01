use std::ffi::{CStr, c_char, c_int};
use std::path::Path;
use std::ptr;

use libloading::Library;

use crate::RocmSmiError;

const SUCCESS: i32 = 0;
const INSUFFICIENT_SIZE: i32 = 8;
const VRAM: c_int = 0;
const TEMP_EDGE: u32 = 0;
const TEMP_CURRENT: c_int = 0;

type InitFn = unsafe extern "C" fn(u64) -> i32;
type ShutdownFn = unsafe extern "C" fn() -> i32;
type CountFn = unsafe extern "C" fn(*mut u32) -> i32;
type NameFn = unsafe extern "C" fn(u32, *mut c_char, usize) -> i32;
type U64Fn = unsafe extern "C" fn(u32, *mut u64) -> i32;
type MemoryFn = unsafe extern "C" fn(u32, c_int, *mut u64) -> i32;
type BusyFn = unsafe extern "C" fn(u32, *mut u32) -> i32;
type TemperatureFn = unsafe extern "C" fn(u32, u32, c_int, *mut i64) -> i32;
type CuCountFn = unsafe extern "C" fn(u32, *mut c_int) -> i32;
type ProcessInfoFn = unsafe extern "C" fn(*mut ProcessInfo, *mut u32) -> i32;
type ProcessGpusFn = unsafe extern "C" fn(u32, *mut u32, *mut u32) -> i32;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct ProcessInfo {
    process_id: u32,
    pasid: u32,
    vram_usage: u64,
    sdma_usage: u64,
    cu_occupancy: u32,
}

pub(crate) struct RawDevice {
    pub index: u32,
    pub name: String,
    pub unique_id: u64,
    pub bdf_id: u64,
    pub memory_total: u64,
    pub memory_used: u64,
    pub utilization_percent: Option<u32>,
    pub temperature_millicelsius: Option<i64>,
    pub graphics_version: Option<u64>,
    pub compute_units: Option<u32>,
}

pub(crate) struct Api {
    _library: Library,
    shutdown: ShutdownFn,
    device_count: CountFn,
    device_name: NameFn,
    unique_id: U64Fn,
    pci_id: U64Fn,
    memory_total: MemoryFn,
    memory_used: MemoryFn,
    busy_percent: BusyFn,
    temperature: TemperatureFn,
    graphics_version: Option<U64Fn>,
    compute_units: Option<CuCountFn>,
    process_info: ProcessInfoFn,
    process_gpus: ProcessGpusFn,
}

impl Api {
    pub(crate) fn open(path: &Path) -> Result<Self, RocmSmiError> {
        // SAFETY: The library is retained for the complete lifetime of every
        // copied function pointer, and each pointer uses the vendor header's ABI.
        let library = unsafe { Library::new(path) }.map_err(|error| RocmSmiError::Library {
            path: path.display().to_string(),
            message: error.to_string(),
        })?;
        let init = load_required::<InitFn>(&library, b"rsmi_init\0", "rsmi_init")?;
        let shutdown = load_required::<ShutdownFn>(
            &library,
            b"rsmi_shut_down\0",
            "rsmi_shut_down",
        )?;
        let api = Self {
            device_count: load_required(
                &library,
                b"rsmi_num_monitor_devices\0",
                "rsmi_num_monitor_devices",
            )?,
            device_name: load_required(
                &library,
                b"rsmi_dev_name_get\0",
                "rsmi_dev_name_get",
            )?,
            unique_id: load_required(
                &library,
                b"rsmi_dev_unique_id_get\0",
                "rsmi_dev_unique_id_get",
            )?,
            pci_id: load_required(
                &library,
                b"rsmi_dev_pci_id_get\0",
                "rsmi_dev_pci_id_get",
            )?,
            memory_total: load_required(
                &library,
                b"rsmi_dev_memory_total_get\0",
                "rsmi_dev_memory_total_get",
            )?,
            memory_used: load_required(
                &library,
                b"rsmi_dev_memory_usage_get\0",
                "rsmi_dev_memory_usage_get",
            )?,
            busy_percent: load_required(
                &library,
                b"rsmi_dev_busy_percent_get\0",
                "rsmi_dev_busy_percent_get",
            )?,
            temperature: load_required(
                &library,
                b"rsmi_dev_temp_metric_get\0",
                "rsmi_dev_temp_metric_get",
            )?,
            graphics_version: load_optional(
                &library,
                b"rsmi_dev_target_graphics_version_get\0",
            ),
            compute_units: load_optional(&library, b"rsmi_dev_cu_num_get\0"),
            process_info: load_required(
                &library,
                b"rsmi_compute_process_info_get\0",
                "rsmi_compute_process_info_get",
            )?,
            process_gpus: load_required(
                &library,
                b"rsmi_compute_process_gpus_get\0",
                "rsmi_compute_process_gpus_get",
            )?,
            _library: library,
            shutdown,
        };
        check("rsmi_init", unsafe { init(0) })?;
        Ok(api)
    }

    pub(crate) fn devices(&self) -> Result<Vec<RawDevice>, RocmSmiError> {
        let mut count = 0;
        check("rsmi_num_monitor_devices", unsafe {
            (self.device_count)(&mut count)
        })?;
        (0..count).map(|index| self.device(index)).collect()
    }

    pub(crate) fn process_counts(&self) -> Result<Vec<usize>, RocmSmiError> {
        let mut device_count = 0;
        check("rsmi_num_monitor_devices", unsafe {
            (self.device_count)(&mut device_count)
        })?;
        let mut counts = vec![0; device_count as usize];
        let mut process_count = 0;
        check("rsmi_compute_process_info_get", unsafe {
            (self.process_info)(ptr::null_mut(), &mut process_count)
        })?;
        if process_count == 0 {
            return Ok(counts);
        }
        for _ in 0..3 {
            let mut processes = vec![ProcessInfo::default(); process_count as usize];
            let mut capacity = process_count;
            let status = unsafe { (self.process_info)(processes.as_mut_ptr(), &mut capacity) };
            if status == INSUFFICIENT_SIZE {
                process_count = capacity;
                continue;
            }
            check("rsmi_compute_process_info_get", status)?;
            processes.truncate(capacity as usize);
            for process in processes {
                for device_index in self.process_devices(process.process_id)? {
                    let count = counts.get_mut(device_index as usize).ok_or_else(|| {
                        RocmSmiError::status("rsmi_compute_process_gpus_get:index", -1)
                    })?;
                    *count += 1;
                }
            }
            return Ok(counts);
        }
        Err(RocmSmiError::ProcessInventoryUnstable)
    }

    fn device(&self, index: u32) -> Result<RawDevice, RocmSmiError> {
        let mut name = [0 as c_char; 256];
        check("rsmi_dev_name_get", unsafe {
            (self.device_name)(index, name.as_mut_ptr(), name.len())
        })?;
        let name = unsafe { CStr::from_ptr(name.as_ptr()) }
            .to_str()
            .map_err(|error| RocmSmiError::Utf8 {
                field: "device name",
                message: error.to_string(),
            })?
            .to_owned();
        Ok(RawDevice {
            index,
            name,
            unique_id: required_u64("rsmi_dev_unique_id_get", self.unique_id, index)?,
            bdf_id: required_u64("rsmi_dev_pci_id_get", self.pci_id, index)?,
            memory_total: required_memory(
                "rsmi_dev_memory_total_get",
                self.memory_total,
                index,
            )?,
            memory_used: required_memory(
                "rsmi_dev_memory_usage_get",
                self.memory_used,
                index,
            )?,
            utilization_percent: optional_u32(self.busy_percent, index),
            temperature_millicelsius: optional_temperature(self.temperature, index),
            graphics_version: self
                .graphics_version
                .and_then(|function| optional_u64(function, index)),
            compute_units: self.compute_units.and_then(|function| {
                let mut value = 0;
                (unsafe { function(index, &mut value) } == SUCCESS && value >= 0)
                    .then_some(value as u32)
            }),
        })
    }

    fn process_devices(&self, pid: u32) -> Result<Vec<u32>, RocmSmiError> {
        let mut count = 0;
        check("rsmi_compute_process_gpus_get", unsafe {
            (self.process_gpus)(pid, ptr::null_mut(), &mut count)
        })?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let mut devices = vec![0; count as usize];
        check("rsmi_compute_process_gpus_get", unsafe {
            (self.process_gpus)(pid, devices.as_mut_ptr(), &mut count)
        })?;
        devices.truncate(count as usize);
        Ok(devices)
    }
}

impl Drop for Api {
    fn drop(&mut self) {
        // SAFETY: The initialized library handle remains alive until after this call.
        let _ = unsafe { (self.shutdown)() };
    }
}

fn check(operation: &'static str, status: i32) -> Result<(), RocmSmiError> {
    (status == SUCCESS)
        .then_some(())
        .ok_or_else(|| RocmSmiError::status(operation, status))
}

fn required_u64(
    operation: &'static str,
    function: U64Fn,
    index: u32,
) -> Result<u64, RocmSmiError> {
    let mut value = 0;
    check(operation, unsafe { function(index, &mut value) })?;
    Ok(value)
}

fn optional_u64(function: U64Fn, index: u32) -> Option<u64> {
    let mut value = 0;
    (unsafe { function(index, &mut value) } == SUCCESS).then_some(value)
}

fn required_memory(
    operation: &'static str,
    function: MemoryFn,
    index: u32,
) -> Result<u64, RocmSmiError> {
    let mut value = 0;
    check(operation, unsafe { function(index, VRAM, &mut value) })?;
    Ok(value)
}

fn optional_u32(function: BusyFn, index: u32) -> Option<u32> {
    let mut value = 0;
    (unsafe { function(index, &mut value) } == SUCCESS).then_some(value)
}

fn optional_temperature(function: TemperatureFn, index: u32) -> Option<i64> {
    let mut value = 0;
    (unsafe { function(index, TEMP_EDGE, TEMP_CURRENT, &mut value) } == SUCCESS).then_some(value)
}

fn load_required<T: Copy>(
    library: &Library,
    symbol: &'static [u8],
    name: &'static str,
) -> Result<T, RocmSmiError> {
    // SAFETY: Every requested type is copied directly from the matching
    // function declaration in rocm_smi_v2.h.
    unsafe { library.get::<T>(symbol) }
        .map(|value| *value)
        .map_err(|error| RocmSmiError::Symbol {
            name,
            message: error.to_string(),
        })
}

fn load_optional<T: Copy>(library: &Library, symbol: &'static [u8]) -> Option<T> {
    // SAFETY: Optional symbols use the same header-derived signatures as required ones.
    unsafe { library.get::<T>(symbol) }
        .ok()
        .map(|value| *value)
}
