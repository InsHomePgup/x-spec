use crate::models::{CpuSpec, GpuSpec};
use sysinfo::System;

pub fn collect_cpu(sys: &System) -> CpuSpec {
    let first = sys.cpus().first();
    let model = first
        .map(|c| {
            let raw = c.brand().trim();
            match raw.find(" @ ") {
                Some(idx) => raw[..idx].trim().to_string(),
                None => raw.to_string(),
            }
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "未知处理器".to_string());
    let vendor_raw = first.map(|c| c.vendor_id().to_ascii_lowercase()).unwrap_or_default();
    let vendor = if vendor_raw.contains("amd") || model.to_ascii_lowercase().contains("ryzen") {
        "AMD".to_string()
    } else {
        "Intel".to_string()
    };

    let logical = sys.cpus().len() as u32;
    let physical = sys.physical_core_count().unwrap_or(logical as usize) as u32;
    let base_ghz = first
        .map(|c| (c.frequency() as f64 / 1000.0 * 100.0).round() / 100.0)
        .unwrap_or(0.0);

    #[cfg(target_os = "windows")]
    let (socket, max_ghz, l2_mb, l3_mb) = {
        use super::wmi_helpers::{v_str, v_u64, wmi_query_rows};
        let rows = wmi_query_rows(
            "ROOT\\CIMV2",
            "SELECT SocketDesignation, MaxClockSpeed, L2CacheSize, L3CacheSize FROM Win32_Processor",
        );
        if let Some(r) = rows.first() {
            let sock = v_str(r, "SocketDesignation").unwrap_or_else(|| "--".to_string());
            let max_c = v_u64(r, "MaxClockSpeed").unwrap_or(0) as f64 / 1000.0;
            let l2 = v_u64(r, "L2CacheSize").unwrap_or(0) as f64 / 1024.0;
            let l3 = v_u64(r, "L3CacheSize").unwrap_or(0) as f64 / 1024.0;
            (sock, (max_c * 100.0).round() / 100.0, (l2 * 10.0).round() / 10.0, (l3 * 10.0).round() / 10.0)
        } else {
            ("--".to_string(), base_ghz, 0.0, 0.0)
        }
    };

    #[cfg(not(target_os = "windows"))]
    let (socket, max_ghz, l2_mb, l3_mb) = ("--".to_string(), base_ghz, 0.0, 0.0);

    CpuSpec {
        model,
        vendor,
        architecture: std::env::consts::ARCH.to_string(),
        socket,
        process_node: "--".to_string(),
        physical_cores: physical,
        logical_threads: logical,
        core_layout: format!("{physical}C / {logical}T"),
        base_clock_ghz: if base_ghz > 0.0 { base_ghz } else { max_ghz },
        boost_clock_ghz: if max_ghz >= base_ghz { max_ghz } else { base_ghz },
        l2_cache_mb: l2_mb,
        l3_cache_mb: l3_mb,
        tdp_watts: 0,
        avx_support: "SSE / AVX".to_string(),
    }
}

#[cfg(target_os = "windows")]
pub fn collect_gpus() -> Vec<GpuSpec> {
    use super::wmi_helpers::{v_str, wmi_query_rows};
    use std::collections::HashMap;
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    };

    // Map lowercase adapter name fragments -> driver version from WMI
    let mut drivers: HashMap<String, String> = HashMap::new();
    for r in wmi_query_rows("ROOT\\CIMV2", "SELECT Name, DriverVersion FROM Win32_VideoController") {
        if let (Some(name), Some(ver)) = (v_str(&r, "Name"), v_str(&r, "DriverVersion")) {
            drivers.insert(name.to_ascii_lowercase(), ver);
        }
    }

    let mut out = Vec::new();
    unsafe {
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            let mut idx = 0u32;
            while let Ok(adapter) = factory.EnumAdapters1(idx) {
                idx += 1;
                let Ok(desc) = adapter.GetDesc1() else {
                    continue;
                };
                // Skip software WARP adapters
                if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                    continue;
                }
                let end = desc
                    .Description
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(desc.Description.len());
                let name = String::from_utf16_lossy(&desc.Description[..end]).trim().to_string();
                if name.is_empty() {
                    continue;
                }

                let vendor = match desc.VendorId {
                    0x10DE => "NVIDIA",
                    0x1002 => "AMD",
                    0x8086 => "Intel",
                    _ => "Other",
                }
                .to_string();

                let dedicated_gb = desc.DedicatedVideoMemory as f64 / 1_073_741_824.0;
                let is_discrete = dedicated_gb >= 1.5 || desc.VendorId == 0x10DE;
                let vram_gb = if is_discrete {
                    (dedicated_gb * 10.0).round() / 10.0
                } else {
                    (dedicated_gb * 10.0).round() / 10.0
                };
                let name_l = name.to_ascii_lowercase();
                let driver_version = drivers
                    .iter()
                    .find(|(k, _)| name_l.contains(k.as_str()) || k.contains(name_l.as_str()))
                    .map(|(_, v)| v.clone())
                    .unwrap_or_else(|| "--".to_string());

                out.push(GpuSpec {
                    model: name,
                    vendor,
                    kind: if is_discrete { "discrete" } else { "integrated" }.to_string(),
                    vram_gb,
                    vram_type: if is_discrete { "独立显存" } else { "共享系统内存" }.to_string(),
                    memory_bus_bits: 0,
                    pcie_current: if is_discrete { "PCIe" } else { "内部总线" }.to_string(),
                    pcie_max: if is_discrete { "PCIe" } else { "内部总线" }.to_string(),
                    driver_version,
                    direct_x_level: "DX12".to_string(),
                    is_primary_display: false,
                });
            }
        }
    }

    // Sort discrete GPUs first and mark first as primary display
    out.sort_by_key(|g| if g.kind == "discrete" { 0 } else { 1 });
    if let Some(first) = out.first_mut() {
        first.is_primary_display = true;
    }
    if out.is_empty() {
        out.push(GpuSpec {
            model: "未检测到显卡".to_string(),
            vendor: "Other".to_string(),
            kind: "integrated".to_string(),
            vram_gb: 0.0,
            vram_type: "--".to_string(),
            memory_bus_bits: 0,
            pcie_current: "--".to_string(),
            pcie_max: "--".to_string(),
            driver_version: "--".to_string(),
            direct_x_level: "--".to_string(),
            is_primary_display: true,
        });
    }
    out
}

#[cfg(not(target_os = "windows"))]
pub fn collect_gpus() -> Vec<GpuSpec> {
    vec![GpuSpec {
        model: "Non-Windows GPU".to_string(),
        vendor: "Other".to_string(),
        kind: "integrated".to_string(),
        vram_gb: 0.0,
        vram_type: "--".to_string(),
        memory_bus_bits: 0,
        pcie_current: "--".to_string(),
        pcie_max: "--".to_string(),
        driver_version: "--".to_string(),
        direct_x_level: "--".to_string(),
        is_primary_display: true,
    }]
}
