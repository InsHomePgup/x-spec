pub mod cpu_gpu;
pub mod display;
pub mod memory;
pub mod peripherals;
pub mod storage;
pub mod system;
pub mod wmi_helpers;

use crate::models::HardwareProfile;
use chrono::Local;
use sysinfo::System;

pub fn is_process_elevated() -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
        use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                return false;
            }
            let mut elevation = TOKEN_ELEVATION::default();
            let mut ret_len = 0u32;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                Some(&mut elevation as *mut _ as *mut _),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            )
            .is_ok();
            let _ = CloseHandle(token);
            ok && elevation.TokenIsElevated != 0
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn collect_hardware_profile() -> HardwareProfile {
    let mut sys = System::new_all();
    sys.refresh_all();

    let battery = peripherals::collect_battery();
    let has_battery = battery.is_some();

    let (category, identity, motherboard, os) = system::collect_system_and_board(has_battery);
    let cpu = cpu_gpu::collect_cpu(&sys);
    let gpus = cpu_gpu::collect_gpus();
    let (memory, free_mem_slots, mem_form_factor) = memory::collect_memory(&sys);
    let storage = storage::collect_storage();
    let displays = display::collect_displays();
    let expansion = peripherals::collect_expansion(free_mem_slots, mem_form_factor, storage.len());

    let display_name = format!("{} {}", identity.brand, identity.model).trim().to_string();
    let collected_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    HardwareProfile {
        id: os.hostname.clone(),
        display_name,
        subtitle: motherboard.model.clone(),
        category,
        collected_at,
        identity,
        cpu,
        gpus,
        memory,
        storage,
        displays,
        motherboard,
        battery,
        expansion,
        os,
    }
}

#[cfg(test)]
mod tests {
    use super::display::parse_edid_basic;
    use super::memory::decode_memory_type;
    use super::system::resolve_identity;
    use super::wmi_helpers::is_oem_placeholder;

    #[test]
    fn filters_oem_placeholders() {
        assert!(is_oem_placeholder("System Product Name"));
        assert!(is_oem_placeholder("To be filled by O.E.M."));
        assert!(is_oem_placeholder("Default string"));
        assert!(!is_oem_placeholder("ROG STRIX X870-F GAMING WIFI"));
    }

    #[test]
    fn resolves_laptop_vs_diy_desktop_identity() {
        let laptop = resolve_identity(true, "Lenovo", "XiaoXin Pro 14", "82SJ", "LENOVO", "LNVNB161216");
        assert_eq!(laptop.source_label, "整机型号");
        assert_eq!(laptop.model, "XiaoXin Pro 14");
        assert_eq!(laptop.sku_or_spec, "82SJ");

        let desktop = resolve_identity(
            false,
            "System manufacturer",
            "System Product Name",
            "",
            "ASUSTeK COMPUTER INC.",
            "ROG STRIX X870-F GAMING WIFI",
        );
        assert_eq!(desktop.source_label, "主板型号");
        assert_eq!(desktop.brand, "ASUS");
        assert_eq!(desktop.model, "ROG STRIX X870-F GAMING WIFI");
    }

    #[test]
    fn decodes_smbios_memory_types() {
        assert_eq!(decode_memory_type(26), "DDR4");
        assert_eq!(decode_memory_type(34), "DDR5");
        assert_eq!(decode_memory_type(36), "LPDDR5X");
    }

    #[test]
    fn parses_edid_dimensions_and_name() {
        let mut edid = [0u8; 128];
        edid[21] = 60; // 60 cm
        edid[22] = 34; // 34 cm (~27")
        edid[54..72].copy_from_slice(&[
            0, 0, 0, 0xFC, 0, b'L', b'G', b' ', b'2', b'7', b'G', b'R', b'\n', b' ', b' ', b' ', b' ', b' ',
        ]);
        let (name, inches) = parse_edid_basic(&edid).unwrap_or_default();
        assert_eq!(name, "LG 27GR");
        assert!((inches - 27.2).abs() < 0.3);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn smoke_collect_real_windows_profile() {
        let profile = super::collect_hardware_profile();
        println!(
            "HOST_PROFILE: {} | {} | {} | CPU={} | GPUs={} | RAM={}GB | Disks={} | Displays={} | Elevated={}",
            profile.category,
            profile.identity.source_label,
            profile.display_name,
            profile.cpu.model,
            profile.gpus.len(),
            profile.memory.total_gb,
            profile.storage.len(),
            profile.displays.len(),
            super::is_process_elevated(),
        );
        assert!(!profile.cpu.model.is_empty());
        assert!(profile.memory.total_gb > 0);
    }
}
