//! Safe, minimal bindings for the ROCm SMI subset used by accelerator discovery.

#[allow(unsafe_code)]
mod ffi;
#[allow(unsafe_code)]
mod hsa_ffi;

use std::path::Path;

use thiserror::Error;

use ffi::{Api, RawDevice};
use hsa_ffi::HsaApi;

#[derive(Debug, Clone, PartialEq)]
pub struct RocmSmiDevice {
    pub index: u32,
    pub name: String,
    pub unique_id: u64,
    pub bdf_id: u64,
    pub memory_total: u64,
    pub memory_used: u64,
    pub utilization_percent: Option<u32>,
    pub temperature_celsius: Option<f64>,
    pub graphics_version: Option<u64>,
    pub compute_units: Option<u32>,
    pub process_count: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RocmSmiSnapshot {
    pub devices: Vec<RocmSmiDevice>,
    pub process_error: Option<String>,
}

pub struct RocmSmi {
    api: Api,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HsaAgent {
    pub name: String,
    pub uuid: String,
    pub bdf_id: Option<u64>,
}

pub struct Hsa {
    api: HsaApi,
}

impl Hsa {
    pub fn open(path: &Path) -> Result<Self, HsaError> {
        Ok(Self {
            api: HsaApi::open(path)?,
        })
    }

    pub fn agents(&self) -> Result<Vec<HsaAgent>, HsaError> {
        self.api.agents()
    }
}

impl RocmSmi {
    pub fn open(path: &Path) -> Result<Self, RocmSmiError> {
        Ok(Self {
            api: Api::open(path)?,
        })
    }

    pub fn snapshot(&self) -> Result<RocmSmiSnapshot, RocmSmiError> {
        let process_counts = self.api.process_counts();
        let (counts, process_error) = match process_counts {
            Ok(counts) => (Some(counts), None),
            Err(error) => (None, Some(error.to_string())),
        };
        let devices = self
            .api
            .devices()?
            .into_iter()
            .map(|device| to_device(device, counts.as_deref()))
            .collect();
        Ok(RocmSmiSnapshot {
            devices,
            process_error,
        })
    }
}

fn to_device(device: RawDevice, process_counts: Option<&[usize]>) -> RocmSmiDevice {
    RocmSmiDevice {
        index: device.index,
        name: device.name,
        unique_id: device.unique_id,
        bdf_id: device.bdf_id,
        memory_total: device.memory_total,
        memory_used: device.memory_used,
        utilization_percent: device.utilization_percent,
        temperature_celsius: device
            .temperature_millicelsius
            .map(|value| value as f64 / 1_000.0),
        graphics_version: device.graphics_version,
        compute_units: device.compute_units,
        process_count: process_counts.and_then(|counts| counts.get(device.index as usize).copied()),
    }
}

#[derive(Debug, Error)]
pub enum RocmSmiError {
    #[error("failed to load ROCm SMI library {path}: {message}")]
    Library { path: String, message: String },
    #[error("ROCm SMI symbol {name} is unavailable: {message}")]
    Symbol { name: &'static str, message: String },
    #[error("ROCm SMI call {operation} failed with status {status}")]
    Status {
        operation: &'static str,
        status: i32,
    },
    #[error("ROCm SMI returned invalid UTF-8 for {field}: {message}")]
    Utf8 {
        field: &'static str,
        message: String,
    },
    #[error("ROCm SMI process inventory changed too quickly to obtain a stable snapshot")]
    ProcessInventoryUnstable,
}

#[derive(Debug, Error)]
pub enum HsaError {
    #[error("failed to load HSA runtime library {path}: {message}")]
    Library { path: String, message: String },
    #[error("HSA runtime symbol {name} is unavailable: {message}")]
    Symbol { name: &'static str, message: String },
    #[error("HSA runtime call {operation} failed with status {status}")]
    Status {
        operation: &'static str,
        status: i32,
    },
    #[error("HSA runtime returned invalid UTF-8 for {field}: {message}")]
    Utf8 {
        field: &'static str,
        message: String,
    },
}

impl HsaError {
    pub(crate) fn status(operation: &'static str, status: i32) -> Self {
        Self::Status { operation, status }
    }
}

impl RocmSmiError {
    pub(crate) fn status(operation: &'static str, status: i32) -> Self {
        Self::Status { operation, status }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_values_are_converted_without_changing_identity_or_units() {
        let device = to_device(
            RawDevice {
                index: 1,
                name: "ZIFANG".to_owned(),
                unique_id: 0x6f87_50a1_9eee_21e1,
                bdf_id: 0x600,
                memory_total: 34_342_961_152,
                memory_used: 2_150_400,
                utilization_percent: Some(7),
                temperature_millicelsius: Some(34_000),
                graphics_version: Some(916),
                compute_units: Some(60),
            },
            Some(&[0, 2]),
        );

        assert_eq!(device.unique_id, 0x6f87_50a1_9eee_21e1);
        assert_eq!(device.memory_total, 34_342_961_152);
        assert_eq!(device.temperature_celsius, Some(34.0));
        assert_eq!(device.process_count, Some(2));
    }
}
