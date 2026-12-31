use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub is_elevated: bool,
    pub version: String,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemIdentity {
    pub brand: String,
    pub model: String,
    pub sku_or_spec: String,
    pub source_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuSpec {
    pub model: String,
    pub vendor: String,
    pub architecture: String,
    pub socket: String,
    pub process_node: String,
    pub physical_cores: u32,
    pub logical_threads: u32,
    pub core_layout: String,
    pub base_clock_ghz: f64,
    pub boost_clock_ghz: f64,
    pub l2_cache_mb: f64,
    pub l3_cache_mb: f64,
    pub tdp_watts: u32,
    pub avx_support: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuSpec {
    pub model: String,
    pub vendor: String,
    pub kind: String,
    pub vram_gb: f64,
    pub vram_type: String,
    pub memory_bus_bits: u32,
    pub pcie_current: String,
    pub pcie_max: String,
    pub driver_version: String,
    pub direct_x_level: String,
    pub is_primary_display: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryModule {
    pub slot_label: String,
    pub occupied: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity_gb: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rated_speed_mt: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_speed_mt: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form_factor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timings: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemorySpec {
    pub total_gb: u64,
    pub r#type: String,
    pub channel_mode: String,
    pub slots_total: u32,
    pub slots_used: u32,
    pub rated_speed_mt: u32,
    pub current_speed_mt: u32,
    pub xmp_or_expo_enabled: Option<bool>,
    pub soldered: bool,
    pub modules: Vec<MemoryModule>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageSpec {
    pub model: String,
    pub interface_type: String,
    pub protocol: String,
    pub capacity_gb: u64,
    pub used_gb: u64,
    pub pcie_current: String,
    pub pcie_max: String,
    pub health_percent: u32,
    pub power_on_hours: u64,
    pub total_bytes_written_tb: f64,
    pub temperature_c: Option<i32>,
    pub firmware: String,
    pub is_system_drive: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplaySpec {
    pub name: String,
    pub panel_model: String,
    pub size_inches: f64,
    pub resolution: String,
    pub current_refresh_hz: u32,
    pub max_refresh_hz: u32,
    pub panel_type: String,
    pub color_depth_bits: u32,
    pub hdr_supported: bool,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MotherboardSpec {
    pub manufacturer: String,
    pub model: String,
    pub chipset: String,
    pub bios_version: String,
    pub bios_date: String,
    pub boot_mode: String,
    pub secure_boot: bool,
    pub tpm_version: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatterySpec {
    pub present: bool,
    pub design_capacity_wh: f64,
    pub full_charge_capacity_wh: f64,
    pub health_percent: u32,
    pub cycle_count: u32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpansionSpec {
    pub free_memory_slots: u32,
    pub free_m2_slots: u32,
    pub free_pcie_slots: u32,
    pub memory_form_factor: String,
    pub m2_spec_note: String,
    pub network_adapter: String,
    pub audio_codec: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OsSpec {
    pub name: String,
    pub edition: String,
    pub build: String,
    pub kernel_arch: String,
    pub install_date: String,
    pub uptime_label: String,
    pub hostname: String,
    pub power_plan: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareProfile {
    pub id: String,
    pub display_name: String,
    pub subtitle: String,
    pub category: String,
    pub collected_at: String,
    pub identity: SystemIdentity,
    pub cpu: CpuSpec,
    pub gpus: Vec<GpuSpec>,
    pub memory: MemorySpec,
    pub storage: Vec<StorageSpec>,
    pub displays: Vec<DisplaySpec>,
    pub motherboard: MotherboardSpec,
    pub battery: Option<BatterySpec>,
    pub expansion: ExpansionSpec,
    pub os: OsSpec,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VitalsSample {
    pub timestamp: i64,
    pub cpu_temp_c: Option<f64>,
    pub cpu_clock_ghz: f64,
    pub cpu_usage_pct: u32,
    pub cpu_power_w: Option<f64>,
    pub gpu_temp_c: Option<f64>,
    pub gpu_power_w: Option<f64>,
    pub gpu_usage_pct: u32,
    pub memory_used_gb: f64,
    pub memory_usage_pct: u32,
    pub fan_rpm: Option<u32>,
}
