use crate::collectors;
use crate::error::XSpecError;
use crate::models::{HardwareProfile, RuntimeInfo, VitalsSample};
use crate::sensors::VitalsMonitor;
use tauri::State;

#[tauri::command]
pub fn get_runtime_info() -> RuntimeInfo {
    RuntimeInfo {
        is_elevated: collectors::is_process_elevated(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}

#[tauri::command]
pub async fn get_hardware_profile() -> Result<HardwareProfile, XSpecError> {
    tauri::async_runtime::spawn_blocking(collectors::collect_hardware_profile)
        .await
        .map_err(|e| XSpecError::Collection(e.to_string()))
}

#[tauri::command]
pub fn sample_vitals(monitor: State<'_, VitalsMonitor>) -> Result<VitalsSample, XSpecError> {
    monitor.sample()
}
