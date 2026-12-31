use crate::models::{MotherboardSpec, OsSpec, SystemIdentity};
use super::wmi_helpers::{clean_str, format_uptime, is_oem_placeholder};
use sysinfo::System;

pub fn resolve_identity(
    is_laptop: bool,
    cs_vendor: &str,
    cs_model: &str,
    cs_sku: &str,
    mb_vendor: &str,
    mb_model: &str,
) -> SystemIdentity {
    let cs_valid = !is_oem_placeholder(cs_model);
    if is_laptop && cs_valid {
        let brand = if is_oem_placeholder(cs_vendor) {
            clean_str(mb_vendor)
        } else {
            clean_str(cs_vendor)
        };
        let sku = if is_oem_placeholder(cs_sku) {
            "整机".to_string()
        } else {
            clean_str(cs_sku)
        };
        SystemIdentity {
            brand,
            model: clean_str(cs_model),
            sku_or_spec: sku,
            source_label: "整机型号".to_string(),
        }
    } else {
        let brand = if is_oem_placeholder(mb_vendor) {
            clean_str(cs_vendor)
        } else {
            shorten_vendor(mb_vendor)
        };
        let model = if is_oem_placeholder(mb_model) {
            if cs_valid {
                clean_str(cs_model)
            } else {
                "未知主板型号".to_string()
            }
        } else {
            clean_str(mb_model)
        };
        SystemIdentity {
            brand,
            model,
            sku_or_spec: if is_laptop { "整机".to_string() } else { "主板".to_string() },
            source_label: "主板型号".to_string(),
        }
    }
}

pub fn shorten_vendor(raw: &str) -> String {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("asustek") {
        "ASUS".to_string()
    } else if lower.contains("gigabyte") {
        "GIGABYTE".to_string()
    } else if lower.contains("micro-star") || lower == "msi" {
        "MSI".to_string()
    } else if lower.contains("asrock") {
        "ASRock".to_string()
    } else if lower.contains("lenovo") {
        "Lenovo".to_string()
    } else if lower.contains("dell") {
        "Dell".to_string()
    } else if lower.contains("hewlett") || lower == "hp" {
        "HP".to_string()
    } else if lower.contains("colorful") {
        "Colorful".to_string()
    } else {
        trimmed.to_string()
    }
}

fn format_wmi_date(raw: &str) -> String {
    if raw.len() >= 8 && raw.chars().take(8).all(|c| c.is_ascii_digit()) {
        format!("{}-{}-{}", &raw[0..4], &raw[4..6], &raw[6..8])
    } else {
        raw.trim().to_string()
    }
}

#[cfg(target_os = "windows")]
fn read_reg_string(subkey: &str, value_name: &str) -> Option<String> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ,
    };

    let subkey_w = HSTRING::from(subkey);
    let value_w = HSTRING::from(value_name);
    let mut hkey = HKEY::default();
    unsafe {
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey_w.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return None;
        }
        let mut reg_type = REG_SZ;
        let mut size = 512u32;
        let mut buf = vec![0u8; size as usize];
        let res = RegQueryValueExW(
            hkey,
            PCWSTR(value_w.as_ptr()),
            None,
            Some(&mut reg_type),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if res.is_err() {
            return None;
        }
        // REG_DWORD == 4
        if reg_type.0 == 4 && size >= 4 {
            let val = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
            return Some(val.to_string());
        }
        if size < 2 {
            return None;
        }
        let u16_slice = std::slice::from_raw_parts(buf.as_ptr() as *const u16, (size / 2) as usize);
        let end = u16_slice.iter().position(|&c| c == 0).unwrap_or(u16_slice.len());
        let s = String::from_utf16_lossy(&u16_slice[..end]).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }
}

#[cfg(target_os = "windows")]
pub fn collect_system_and_board(has_battery: bool) -> (String, SystemIdentity, MotherboardSpec, OsSpec) {
    use super::wmi_helpers::{v_str, v_u16_array, wmi_query_rows};

    let cs_rows = wmi_query_rows(
        "ROOT\\CIMV2",
        "SELECT Manufacturer, Model, SystemSKUNumber FROM Win32_ComputerSystem",
    );
    let cs_vendor = cs_rows.first().and_then(|r| v_str(r, "Manufacturer")).unwrap_or_default();
    let cs_model = cs_rows.first().and_then(|r| v_str(r, "Model")).unwrap_or_default();
    let cs_sku = cs_rows.first().and_then(|r| v_str(r, "SystemSKUNumber")).unwrap_or_default();

    let bb_rows = wmi_query_rows(
        "ROOT\\CIMV2",
        "SELECT Manufacturer, Product FROM Win32_BaseBoard",
    );
    let mb_vendor = bb_rows.first().and_then(|r| v_str(r, "Manufacturer")).unwrap_or_default();
    let mb_model = bb_rows.first().and_then(|r| v_str(r, "Product")).unwrap_or_default();

    let enc_rows = wmi_query_rows("ROOT\\CIMV2", "SELECT ChassisTypes FROM Win32_SystemEnclosure");
    let laptop_chassis = enc_rows
        .first()
        .map(|r| v_u16_array(r, "ChassisTypes"))
        .unwrap_or_default()
        .iter()
        .any(|t| matches!(t, 8 | 9 | 10 | 11 | 12 | 14 | 30 | 31 | 32));

    let is_laptop = has_battery || laptop_chassis;
    let category = if is_laptop { "laptop" } else { "desktop" }.to_string();

    let bios_rows = wmi_query_rows(
        "ROOT\\CIMV2",
        "SELECT SMBIOSBIOSVersion, ReleaseDate FROM Win32_BIOS",
    );
    let bios_version = bios_rows
        .first()
        .and_then(|r| v_str(r, "SMBIOSBIOSVersion"))
        .unwrap_or_else(|| "未知".to_string());
    let bios_date = bios_rows
        .first()
        .and_then(|r| v_str(r, "ReleaseDate"))
        .map(|d| format_wmi_date(&d))
        .unwrap_or_else(|| "--".to_string());

    let identity = resolve_identity(is_laptop, &cs_vendor, &cs_model, &cs_sku, &mb_vendor, &mb_model);

    let motherboard = MotherboardSpec {
        manufacturer: if mb_vendor.is_empty() { "未知".to_string() } else { mb_vendor },
        model: if is_oem_placeholder(&mb_model) { "未知型号".to_string() } else { mb_model },
        chipset: "通过主板型号识别".to_string(),
        bios_version,
        bios_date,
        boot_mode: "UEFI".to_string(),
        secure_boot: read_reg_string("SYSTEM\\CurrentControlSet\\Control\\SecureBoot\\State", "UEFISecureBootEnabled")
            .map(|v| v == "1")
            .unwrap_or(false),
        tpm_version: "2.0".to_string(),
    };

    let os_name = read_reg_string("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "ProductName")
        .unwrap_or_else(|| System::name().unwrap_or_else(|| "Windows".to_string()));
    let build_num = read_reg_string("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "CurrentBuildNumber")
        .unwrap_or_default();
    let ubr = read_reg_string("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "UBR")
        .unwrap_or_default();
    let fixed_os_name = if build_num.parse::<u32>().unwrap_or(0) >= 22000 && os_name.contains("Windows 10") {
        os_name.replace("Windows 10", "Windows 11")
    } else {
        os_name
    };
    let edition = read_reg_string("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "DisplayVersion")
        .unwrap_or_else(|| System::os_version().unwrap_or_default());
    let build = if !build_num.is_empty() && !ubr.is_empty() {
        format!("{build_num}.{ubr}")
    } else if !build_num.is_empty() {
        build_num
    } else {
        System::kernel_version().unwrap_or_else(|| "--".to_string())
    };

    let power_rows = wmi_query_rows(
        "ROOT\\CIMV2\\power",
        "SELECT ElementName FROM Win32_PowerPlan WHERE IsActive=True",
    );
    let power_plan = power_rows
        .first()
        .and_then(|r| v_str(r, "ElementName"))
        .unwrap_or_else(|| "平衡".to_string());

    let os = OsSpec {
        name: fixed_os_name,
        edition,
        build,
        kernel_arch: std::env::consts::ARCH.to_string(),
        install_date: "--".to_string(),
        uptime_label: format_uptime(System::uptime()),
        hostname: System::host_name().unwrap_or_else(|| "PC".to_string()),
        power_plan,
    };

    (category, identity, motherboard, os)
}

#[cfg(not(target_os = "windows"))]
pub fn collect_system_and_board(_has_battery: bool) -> (String, SystemIdentity, MotherboardSpec, OsSpec) {
    let identity = resolve_identity(false, "Generic", "System Product Name", "", "Generic", "Linux Dev Host");
    let motherboard = MotherboardSpec {
        manufacturer: "Generic".to_string(),
        model: "Non-Windows Host".to_string(),
        chipset: "--".to_string(),
        bios_version: "--".to_string(),
        bios_date: "--".to_string(),
        boot_mode: "UEFI".to_string(),
        secure_boot: false,
        tpm_version: "--".to_string(),
    };
    let os = OsSpec {
        name: System::name().unwrap_or_else(|| "OS".to_string()),
        edition: System::os_version().unwrap_or_default(),
        build: System::kernel_version().unwrap_or_default(),
        kernel_arch: std::env::consts::ARCH.to_string(),
        install_date: "--".to_string(),
        uptime_label: format_uptime(System::uptime()),
        hostname: System::host_name().unwrap_or_else(|| "host".to_string()),
        power_plan: "--".to_string(),
    };
    ("desktop".to_string(), identity, motherboard, os)
}
