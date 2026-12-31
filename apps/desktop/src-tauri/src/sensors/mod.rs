use crate::error::XSpecError;
use crate::models::VitalsSample;
use chrono::Utc;
use std::sync::Mutex;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

pub struct VitalsMonitor {
    sys: Mutex<System>,
}

impl Default for VitalsMonitor {
    fn default() -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );
        sys.refresh_cpu_all();
        sys.refresh_memory();
        Self { sys: Mutex::new(sys) }
    }
}

impl VitalsMonitor {
    pub fn sample(&self) -> Result<VitalsSample, XSpecError> {
        let mut sys = self
            .sys
            .lock()
            .map_err(|_| XSpecError::StateLock("VitalsMonitor".to_string()))?;

        sys.refresh_cpu_usage();
        sys.refresh_cpu_frequency();
        sys.refresh_memory();

        let cpu_usage = sys.global_cpu_usage().round().clamp(0.0, 100.0) as u32;
        let cpu_clock_ghz = {
            let cpus = sys.cpus();
            if cpus.is_empty() {
                0.0
            } else {
                let sum_mhz: u64 = cpus.iter().map(|c| c.frequency()).sum();
                let avg_ghz = (sum_mhz as f64 / cpus.len() as f64) / 1000.0;
                (avg_ghz * 100.0).round() / 100.0
            }
        };

        let total_mem = sys.total_memory();
        let used_mem = sys.used_memory();
        let used_gb = (used_mem as f64 / 1_073_741_824.0 * 10.0).round() / 10.0;
        let mem_pct = if total_mem > 0 {
            ((used_mem as f64 / total_mem as f64) * 100.0).round().clamp(0.0, 100.0) as u32
        } else {
            0
        };

        Ok(VitalsSample {
            timestamp: Utc::now().timestamp_millis(),
            cpu_temp_c: None, // Ring-0/PawnIO optional phase 4
            cpu_clock_ghz,
            cpu_usage_pct: cpu_usage,
            cpu_power_w: None,
            gpu_temp_c: None, // NVML/ADLX phase 4
            gpu_power_w: None,
            gpu_usage_pct: 0,
            memory_used_gb: used_gb,
            memory_usage_pct: mem_pct,
            fan_rpm: None,
        })
    }
}
