use crate::models::{MemoryModule, MemorySpec};
use sysinfo::System;

pub fn decode_memory_type(code: u64) -> &'static str {
    match code {
        26 => "DDR4",
        30 => "LPDDR4",
        34 => "DDR5",
        35 => "LPDDR5",
        36 => "LPDDR5X",
        24 => "DDR3",
        _ => "DDR",
    }
}

pub fn decode_form_factor(code: u64, mem_type: &str) -> &'static str {
    if mem_type.starts_with("LPDDR") {
        return "板载";
    }
    match code {
        8 => "DIMM",
        12 => "SO-DIMM",
        13 => "SO-DIMM",
        _ => "DIMM",
    }
}

#[cfg(target_os = "windows")]
pub fn collect_memory(sys: &System) -> (MemorySpec, u32, String) {
    use super::wmi_helpers::{v_str, v_u64, wmi_query_rows};

    let array_rows = wmi_query_rows(
        "ROOT\\CIMV2",
        "SELECT MemoryDevices FROM Win32_PhysicalMemoryArray",
    );
    let total_slots_from_array = array_rows
        .iter()
        .filter_map(|r| v_u64(r, "MemoryDevices"))
        .sum::<u64>() as u32;

    let rows = wmi_query_rows(
        "ROOT\\CIMV2",
        "SELECT DeviceLocator, BankLabel, Capacity, Manufacturer, PartNumber, Speed, ConfiguredClockSpeed, SMBIOSMemoryType, FormFactor FROM Win32_PhysicalMemory",
    );

    let mut modules = Vec::new();
    let mut mem_type = "DDR4".to_string();
    let mut form_factor = "DIMM".to_string();
    let mut total_bytes = 0u64;
    let mut max_rated = 0u32;
    let mut max_current = 0u32;

    for (idx, r) in rows.iter().enumerate() {
        let cap_bytes = v_u64(r, "Capacity").unwrap_or(0);
        if cap_bytes == 0 {
            continue;
        }
        total_bytes = total_bytes.saturating_add(cap_bytes);
        let cap_gb = (cap_bytes as f64 / 1_073_741_824.0).round() as u64;
        let t_code = v_u64(r, "SMBIOSMemoryType").unwrap_or(0);
        let ff_code = v_u64(r, "FormFactor").unwrap_or(0);
        let t_str = decode_memory_type(t_code);
        if idx == 0 && t_code != 0 {
            mem_type = t_str.to_string();
            form_factor = decode_form_factor(ff_code, t_str).to_string();
        }
        let rated = v_u64(r, "Speed").unwrap_or(0) as u32;
        let current = v_u64(r, "ConfiguredClockSpeed").unwrap_or(rated as u64) as u32;
        if rated > max_rated {
            max_rated = rated;
        }
        if current > max_current {
            max_current = current;
        }
        let slot_label = v_str(r, "DeviceLocator")
            .or_else(|| v_str(r, "BankLabel"))
            .unwrap_or_else(|| format!("DIMM_{}", idx + 1));
        let ff_enum = match decode_form_factor(ff_code, t_str) {
            "板载" => "Soldered",
            "SO-DIMM" => "SO-DIMM",
            _ => "DIMM",
        }
        .to_string();

        modules.push(MemoryModule {
            slot_label,
            occupied: true,
            capacity_gb: Some(cap_gb),
            manufacturer: v_str(r, "Manufacturer"),
            part_number: v_str(r, "PartNumber"),
            rated_speed_mt: if rated > 0 { Some(rated) } else { None },
            current_speed_mt: if current > 0 { Some(current) } else { None },
            form_factor: Some(ff_enum),
            timings: None,
        });
    }

    let slots_used = modules.len() as u32;
    let slots_total = total_slots_from_array.max(slots_used).max(1);
    let free_slots = slots_total.saturating_sub(slots_used);
    for i in slots_used..slots_total.min(8) {
        modules.push(MemoryModule {
            slot_label: format!("Slot {}", i + 1),
            occupied: false,
            capacity_gb: None,
            manufacturer: None,
            part_number: None,
            rated_speed_mt: None,
            current_speed_mt: None,
            form_factor: None,
            timings: None,
        });
    }

    let soldered = form_factor == "板载";
    let total_gb = if total_bytes > 0 {
        (total_bytes as f64 / 1_073_741_824.0).round() as u64
    } else {
        (sys.total_memory() as f64 / 1_073_741_824.0).round() as u64
    };
    let channel_mode = if slots_used >= 2 || soldered { "dual" } else { "single" }.to_string();
    let xmp = if soldered || max_rated == 0 {
        None
    } else {
        Some(max_current >= max_rated.saturating_sub(200))
    };

    let spec = MemorySpec {
        total_gb,
        r#type: mem_type,
        channel_mode,
        slots_total,
        slots_used,
        rated_speed_mt: max_rated,
        current_speed_mt: if max_current > 0 { max_current } else { max_rated },
        xmp_or_expo_enabled: xmp,
        soldered,
        modules,
    };
    (spec, if soldered { 0 } else { free_slots }, form_factor)
}

#[cfg(not(target_os = "windows"))]
pub fn collect_memory(sys: &System) -> (MemorySpec, u32, String) {
    let total_gb = (sys.total_memory() as f64 / 1_073_741_824.0).round() as u64;
    let spec = MemorySpec {
        total_gb,
        r#type: "DDR5".to_string(),
        channel_mode: "dual".to_string(),
        slots_total: 2,
        slots_used: 2,
        rated_speed_mt: 0,
        current_speed_mt: 0,
        xmp_or_expo_enabled: None,
        soldered: false,
        modules: Vec::new(),
    };
    (spec, 0, "DIMM".to_string())
}
