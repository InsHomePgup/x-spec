use crate::models::StorageSpec;
use sysinfo::Disks;

#[cfg(target_os = "windows")]
pub fn collect_storage() -> Vec<StorageSpec> {
    use super::wmi_helpers::{v_str, v_u64, wmi_query_rows};
    use std::collections::HashMap;

    let mut total_used_gb = 0u64;
    let mut sys_drive_letter = "C:".to_string();
    let disks = Disks::new_with_refreshed_list();
    for d in disks.list() {
        let mount = d.mount_point().to_string_lossy().to_string();
        let used = d.total_space().saturating_sub(d.available_space());
        if mount.to_ascii_uppercase().starts_with('C') {
            sys_drive_letter = mount;
            total_used_gb = used / 1_000_000_000;
        }
    }
    let _ = sys_drive_letter;

    // Reliability counters (SMART wear, power-on hours, temp) via Storage WMI namespace
    let mut smart_map: HashMap<String, (u32, u64, Option<i32>)> = HashMap::new();
    for r in wmi_query_rows(
        "ROOT\\Microsoft\\Windows\\Storage",
        "SELECT DeviceId, Wear, PowerOnHours, Temperature FROM MSFT_StorageReliabilityCounter",
    ) {
        if let Some(id) = v_str(&r, "DeviceId") {
            let wear = v_u64(&r, "Wear").unwrap_or(0) as u32;
            let health = 100u32.saturating_sub(wear.min(100));
            let poh = v_u64(&r, "PowerOnHours").unwrap_or(0);
            let temp = v_u64(&r, "Temperature").map(|t| t as i32).filter(|&t| t > 0 && t < 120);
            smart_map.insert(id, (health, poh, temp));
        }
    }

    let mut out = Vec::new();
    let phys_rows = wmi_query_rows(
        "ROOT\\Microsoft\\Windows\\Storage",
        "SELECT DeviceId, FriendlyName, Size, BusType, FirmwareVersion, MediaType FROM MSFT_PhysicalDisk",
    );

    for (idx, r) in phys_rows.iter().enumerate() {
        let model = v_str(r, "FriendlyName").unwrap_or_else(|| format!("Disk {idx}"));
        let size_gb = v_u64(r, "Size").unwrap_or(0) / 1_000_000_000;
        let bus = v_u64(r, "BusType").unwrap_or(0);
        let is_nvme = bus == 17;
        let iface = if is_nvme { "NVMe" } else if bus == 11 { "SATA" } else { "SSD/HDD" };
        let proto = if is_nvme { "NVMe" } else { "AHCI" };
        let id = v_str(r, "DeviceId").unwrap_or_default();
        let (health, poh, temp) = smart_map.get(&id).copied().unwrap_or((100, 0, None));
        let fw = v_str(r, "FirmwareVersion").unwrap_or_else(|| "--".to_string());

        out.push(StorageSpec {
            model,
            interface_type: if is_nvme { "NVMe" } else { "SATA" }.to_string(),
            protocol: proto.to_string(),
            capacity_gb: size_gb,
            used_gb: if idx == 0 { total_used_gb.min(size_gb) } else { 0 },
            pcie_current: iface.to_string(),
            pcie_max: iface.to_string(),
            health_percent: health,
            power_on_hours: poh,
            total_bytes_written_tb: 0.0,
            temperature_c: temp,
            firmware: fw,
            is_system_drive: idx == 0,
        });
    }

    if out.is_empty() {
        for (idx, r) in wmi_query_rows(
            "ROOT\\CIMV2",
            "SELECT Model, Size, InterfaceType, FirmwareRevision FROM Win32_DiskDrive",
        )
        .iter()
        .enumerate()
        {
            let model = v_str(r, "Model").unwrap_or_else(|| format!("Disk {idx}"));
            let size_gb = v_u64(r, "Size").unwrap_or(0) / 1_000_000_000;
            let is_nvme = model.to_ascii_lowercase().contains("nvme");
            out.push(StorageSpec {
                model,
                interface_type: if is_nvme { "NVMe" } else { "SATA" }.to_string(),
                protocol: if is_nvme { "NVMe" } else { "AHCI" }.to_string(),
                capacity_gb: size_gb,
                used_gb: if idx == 0 { total_used_gb.min(size_gb) } else { 0 },
                pcie_current: if is_nvme { "NVMe" } else { "SATA" }.to_string(),
                pcie_max: if is_nvme { "NVMe" } else { "SATA" }.to_string(),
                health_percent: 100,
                power_on_hours: 0,
                total_bytes_written_tb: 0.0,
                temperature_c: None,
                firmware: v_str(r, "FirmwareRevision").unwrap_or_else(|| "--".to_string()),
                is_system_drive: idx == 0,
            });
        }
    }

    out
}

#[cfg(not(target_os = "windows"))]
pub fn collect_storage() -> Vec<StorageSpec> {
    let disks = Disks::new_with_refreshed_list();
    disks
        .list()
        .iter()
        .take(2)
        .enumerate()
        .map(|(idx, d)| {
            let cap = d.total_space() / 1_000_000_000;
            let used = d.total_space().saturating_sub(d.available_space()) / 1_000_000_000;
            StorageSpec {
                model: d.name().to_string_lossy().to_string(),
                interface_type: "NVMe".to_string(),
                protocol: "NVMe".to_string(),
                capacity_gb: cap,
                used_gb: used,
                pcie_current: "--".to_string(),
                pcie_max: "--".to_string(),
                health_percent: 100,
                power_on_hours: 0,
                total_bytes_written_tb: 0.0,
                temperature_c: None,
                firmware: "--".to_string(),
                is_system_drive: idx == 0,
            }
        })
        .collect()
}
