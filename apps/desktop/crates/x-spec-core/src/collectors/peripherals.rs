use crate::models::{BatterySpec, ExpansionSpec};

#[cfg(target_os = "windows")]
pub fn collect_battery() -> Option<BatterySpec> {
    use super::wmi_helpers::{v_u64, wmi_query_rows};
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

    let mut status = SYSTEM_POWER_STATUS::default();
    let has_batt = unsafe {
        GetSystemPowerStatus(&mut status).is_ok() && status.BatteryFlag != 128 && status.BatteryFlag != 255
    };
    if !has_batt {
        return None;
    }

    let design_mwh = wmi_query_rows("ROOT\\WMI", "SELECT DesignedCapacity FROM BatteryStaticData")
        .first()
        .and_then(|r| v_u64(r, "DesignedCapacity"))
        .unwrap_or(0);
    let full_mwh = wmi_query_rows("ROOT\\WMI", "SELECT FullChargedCapacity FROM BatteryFullChargedCapacity")
        .first()
        .and_then(|r| v_u64(r, "FullChargedCapacity"))
        .unwrap_or(0);
    let cycles = wmi_query_rows("ROOT\\WMI", "SELECT CycleCount FROM BatteryCycleCount")
        .first()
        .and_then(|r| v_u64(r, "CycleCount"))
        .unwrap_or(0) as u32;

    if design_mwh == 0 && full_mwh == 0 {
        return None;
    }
    let design_wh = (design_mwh as f64 / 1000.0 * 10.0).round() / 10.0;
    let full_wh = (full_mwh as f64 / 1000.0 * 10.0).round() / 10.0;
    let health_pct = if design_mwh > 0 {
        ((full_mwh as f64 / design_mwh as f64) * 100.0).round().clamp(0.0, 100.0) as u32
    } else {
        100
    };
    let batt_status = if (status.BatteryFlag & 8) != 0 {
        "charging"
    } else if status.ACLineStatus == 1 {
        "ac"
    } else {
        "discharging"
    }
    .to_string();

    Some(BatterySpec {
        present: true,
        design_capacity_wh: design_wh,
        full_charge_capacity_wh: full_wh,
        health_percent: health_pct,
        cycle_count: cycles,
        status: batt_status,
    })
}

#[cfg(not(target_os = "windows"))]
pub fn collect_battery() -> Option<BatterySpec> {
    None
}

#[cfg(target_os = "windows")]
pub fn collect_expansion(
    free_memory_slots: u32,
    memory_form_factor: String,
    storage_count: usize,
) -> ExpansionSpec {
    use super::wmi_helpers::{v_bool, v_str, v_u64, wmi_query_rows};

    let mut free_pcie = 0u32;
    let mut free_m2 = 0u32;
    let mut total_m2 = 0u32;
    for r in wmi_query_rows("ROOT\\CIMV2", "SELECT SlotDesignation, CurrentUsage FROM Win32_SystemSlot") {
        let name = v_str(&r, "SlotDesignation").unwrap_or_default().to_ascii_lowercase();
        let usage = v_u64(&r, "CurrentUsage").unwrap_or(0); // 3 = Available, 4 = In use
        if name.contains("m.2") || name.contains("m2") {
            total_m2 += 1;
            if usage == 3 {
                free_m2 += 1;
            }
        } else if usage == 3 && (name.contains("pci") || name.contains("pcie")) {
            free_pcie += 1;
        }
    }

    let mut nics = Vec::new();
    for r in wmi_query_rows(
        "ROOT\\CIMV2",
        "SELECT Name, PhysicalAdapter, NetEnabled FROM Win32_NetworkAdapter",
    ) {
        if v_bool(&r, "PhysicalAdapter").unwrap_or(false) && v_bool(&r, "NetEnabled").unwrap_or(false) {
            if let Some(name) = v_str(&r, "Name") {
                let low = name.to_ascii_lowercase();
                const EXCLUDED: &[&str] = &[
                    "virtual",
                    "bluetooth",
                    "loopback",
                    "tailscale",
                    "wireguard",
                    "hyper-v",
                    "sing-tun",
                    "singbox",
                    "wintun",
                    "clash",
                    "mihomo",
                    "meta tunnel",
                    "zerotier",
                    "tap-",
                    "vpn",
                    "wan miniport",
                    "ras ",
                    "kdnic",
                ];
                if !EXCLUDED.iter().any(|p| low.contains(p)) {
                    nics.push(name);
                }
            }
        }
    }
    let network_adapter = if nics.is_empty() {
        "未检测到活动物理网卡".to_string()
    } else {
        nics.truncate(2);
        nics.join(" + ")
    };

    let audio_codec = wmi_query_rows("ROOT\\CIMV2", "SELECT Name FROM Win32_SoundDevice")
        .into_iter()
        .filter_map(|r| v_str(&r, "Name"))
        .find(|n| !n.to_ascii_lowercase().contains("virtual"))
        .unwrap_or_else(|| "默认音频设备".to_string());

    let m2_spec_note = if total_m2 > 0 {
        format!("{total_m2}× M.2（已用 {storage_count} / 空余 {free_m2}）")
    } else {
        format!("已安装 {storage_count} 块存储设备")
    };

    ExpansionSpec {
        free_memory_slots,
        free_m2_slots: free_m2,
        free_pcie_slots: free_pcie,
        memory_form_factor,
        m2_spec_note,
        network_adapter,
        audio_codec,
    }
}

#[cfg(not(target_os = "windows"))]
pub fn collect_expansion(
    free_memory_slots: u32,
    memory_form_factor: String,
    storage_count: usize,
) -> ExpansionSpec {
    ExpansionSpec {
        free_memory_slots,
        free_m2_slots: 0,
        free_pcie_slots: 0,
        memory_form_factor,
        m2_spec_note: format!("已安装 {storage_count} 块存储设备"),
        network_adapter: "--".to_string(),
        audio_codec: "--".to_string(),
    }
}
