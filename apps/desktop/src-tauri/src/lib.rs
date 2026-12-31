pub mod collectors;
pub mod commands;
pub mod error;
pub mod models;
pub mod sensors;

use sensors::VitalsMonitor;

pub fn run() {
    let app = tauri::Builder::default()
        .manage(VitalsMonitor::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_runtime_info,
            commands::get_hardware_profile,
            commands::sample_vitals,
        ])
        .build(tauri::generate_context!());

    if let Ok(app) = app {
        app.run(|_app_handle, _event| {});
    }
}
