use crate::benchmark::{format_thousands, XScoreResult};
use crate::models::HardwareProfile;
use crate::{AppWindow, BenchSubItem, MemorySlotItem, SpecRow, WorkloadItem};
use slint::{ModelRc, SharedString, VecModel};
use std::rc::Rc;

fn ss(s: impl AsRef<str>) -> SharedString {
    SharedString::from(s.as_ref())
}

fn row(label: &str, value: impl Into<String>, mono: bool) -> SpecRow {
    SpecRow {
        label: ss(label),
        value: ss(value.into()),
        mono,
    }
}

pub fn format_capacity(gb: u64) -> String {
    if gb >= 1000 {
        let tb = gb as f64 / 1000.0;
        if (tb - tb.round()).abs() < 0.05 {
            format!("{:.0} TB", tb.round())
        } else {
            format!("{tb:.1} TB")
        }
    } else {
        format!("{gb} GB")
    }
}

pub fn apply_profile_to_ui(win: &AppWindow, p: &HardwareProfile) {
    let is_laptop = p.category == "laptop";
    win.set_is_laptop(is_laptop);
    win.set_id_source_label(ss(&p.identity.source_label));
    win.set_id_full_model(ss(format!("{} {}", p.identity.brand, p.identity.model).trim()));
    win.set_id_sku(ss(&p.identity.sku_or_spec));
    win.set_hero_meta(ss(format!(
        "{} · {} {} · Build {} · 已运行 {}",
        if is_laptop { "笔记本" } else { "台式机" },
        p.os.name,
        p.os.edition,
        p.os.build,
        p.os.uptime_label,
    )));

    // CPU
    win.set_cpu_badge(ss(&p.cpu.architecture));
    win.set_cpu_title(ss(&p.cpu.model));
    win.set_cpu_sub(ss(format!("{} 核 {} 线程 · {}", p.cpu.physical_cores, p.cpu.logical_threads, p.cpu.core_layout)));
    win.set_cpu_fl(ss(format!("{:.2} – {:.2} GHz", p.cpu.base_clock_ghz, p.cpu.boost_clock_ghz)));
    win.set_cpu_fr(ss(if p.cpu.l3_cache_mb > 0.0 { format!("L3 {:.0} MB", p.cpu.l3_cache_mb) } else { p.cpu.socket.clone() }));

    // GPU
    let primary_gpu = p.gpus.iter().find(|g| g.is_primary_display).or_else(|| p.gpus.first());
    let extra_gpus = p.gpus.len().saturating_sub(1);
    if let Some(g) = primary_gpu {
        let kind = if g.kind == "discrete" { "独显" } else { "核显" };
        win.set_gpu_badge(ss(if extra_gpus > 0 { format!("{kind} +{extra_gpus}") } else { kind.to_string() }));
        win.set_gpu_title(ss(&g.model));
        win.set_gpu_sub(ss(if g.kind == "discrete" && g.vram_gb > 0.0 { format!("{:.1} GB {}", g.vram_gb, g.vram_type) } else { g.vram_type.clone() }));
        win.set_gpu_fl(ss(&g.pcie_current));
        win.set_gpu_fr(ss(format!("驱动 {}", g.driver_version)));
    }

    // Memory
    win.set_mem_badge(ss(if p.memory.channel_mode == "dual" { "双通道" } else { "单通道" }));
    win.set_mem_title(ss(format!("{} GB {}", p.memory.total_gb, p.memory.r#type)));
    win.set_mem_sub(ss(if p.memory.current_speed_mt > 0 {
        if p.memory.current_speed_mt < p.memory.rated_speed_mt {
            format!("{} MT/s（标称 {}）", p.memory.current_speed_mt, p.memory.rated_speed_mt)
        } else {
            format!("{} MT/s", p.memory.current_speed_mt)
        }
    } else {
        p.expansion.memory_form_factor.clone()
    }));
    win.set_mem_slots_total(p.memory.slots_total.min(4) as i32);
    win.set_mem_slots_used(p.memory.slots_used.min(4) as i32);
    win.set_mem_fr(ss(format!("{}/{} {}", p.memory.slots_used, p.memory.slots_total, if p.memory.soldered { "板载" } else { "插槽" })));

    // Storage
    if let Some(d) = p.storage.iter().find(|s| s.is_system_drive).or_else(|| p.storage.first()) {
        let extra = p.storage.len().saturating_sub(1);
        win.set_disk_badge(ss(if extra > 0 { format!("{} +{extra}盘", d.pcie_current) } else { d.pcie_current.clone() }));
        win.set_disk_title(ss(&d.model));
        win.set_disk_health(d.health_percent as f32 / 100.0);
        win.set_disk_health_label(ss(format!("寿命 {}%", d.health_percent)));
        win.set_disk_fl(ss(format!("{} · {}", format_capacity(d.capacity_gb), d.protocol)));
        win.set_disk_fr(ss(format!("通电 {} h", format_thousands(d.power_on_hours as u32))));
    }

    // Display
    if let Some(d) = p.displays.iter().find(|x| x.is_primary).or_else(|| p.displays.first()) {
        win.set_disp_badge(ss(&d.panel_type));
        win.set_disp_title(ss(&d.name));
        win.set_disp_sub(ss(if d.size_inches > 0.0 { format!("{} · {:.1}\"", d.resolution, d.size_inches) } else { d.resolution.clone() }));
        win.set_disp_fl(ss(if d.current_refresh_hz < d.max_refresh_hz {
            format!("{} Hz（最高 {}）", d.current_refresh_hz, d.max_refresh_hz)
        } else {
            format!("{} Hz", d.current_refresh_hz)
        }));
        win.set_disp_fr(ss(format!("{}-bit", d.color_depth_bits)));
    }

    // Motherboard
    win.set_mb_badge(ss(&p.motherboard.boot_mode));
    win.set_mb_title(ss(&p.motherboard.model));
    win.set_mb_sub(ss(&p.motherboard.manufacturer));
    win.set_mb_fl(ss(format!("BIOS {}", p.motherboard.bios_version)));
    win.set_mb_fr(ss(&p.motherboard.bios_date));

    // Adaptive bottom row
    let total_gb: u64 = p.storage.iter().map(|s| s.capacity_gb).sum();
    win.set_exp_total_storage(ss(format!("整机 {}", format_capacity(total_gb))));
    win.set_exp_free_mem(ss(p.expansion.free_memory_slots.to_string()));
    win.set_exp_total_mem(ss(p.memory.slots_total.to_string()));
    win.set_exp_free_m2(ss(p.expansion.free_m2_slots.to_string()));
    win.set_exp_free_pcie(ss(p.expansion.free_pcie_slots.to_string()));
    win.set_exp_mem_form(ss(&p.expansion.memory_form_factor));
    win.set_exp_m2_note(ss(&p.expansion.m2_spec_note));
    win.set_exp_nic(ss(&p.expansion.network_adapter));
    win.set_exp_audio(ss(&p.expansion.audio_codec));
    win.set_exp_hostname(ss(&p.os.hostname));
    win.set_exp_power_plan(ss(&p.os.power_plan));
    win.set_exp_tpm(ss(format!("TPM {}", p.motherboard.tpm_version)));

    if let Some(b) = &p.battery {
        let st = match b.status.as_str() {
            "ac" => "接通电源",
            "charging" => "充电中",
            _ => "电池供电",
        };
        win.set_batt_status(ss(st));
        win.set_batt_pct_text(ss(format!("{}% 容量保持", b.health_percent)));
        win.set_batt_wh_text(ss(format!("{:.1} / {:.1} Wh", b.full_charge_capacity_wh, b.design_capacity_wh)));
        win.set_batt_ratio(b.health_percent as f32 / 100.0);
        win.set_batt_fl(ss(format!("循环次数 {} 次", b.cycle_count)));
        win.set_batt_fr(ss(format!("电源计划：{}", p.os.power_plan)));
    }

    // Export modal summary
    win.set_export_meta(ss(format!("{} · {} · {} {}", p.identity.source_label, p.identity.sku_or_spec, p.os.name, p.os.edition)));
    win.set_export_cpu(ss(&p.cpu.model));
    win.set_export_gpu(ss(primary_gpu.map(|g| g.model.as_str()).unwrap_or("--")));
    win.set_export_mem(ss(format!("{}GB {} · {}", p.memory.total_gb, p.memory.r#type, if p.memory.channel_mode == "dual" { "双通道" } else { "单通道" })));
    win.set_export_disk(ss(p.storage.first().map(|d| format!("{} ({})", d.model, format_capacity(d.capacity_gb))).unwrap_or_default()));
    win.set_export_disp(ss(p.displays.first().map(|d| format!("{} @ {}Hz", d.resolution, d.current_refresh_hz)).unwrap_or_default()));
    win.set_export_extra(ss(format!("网卡  {}", p.expansion.network_adapter)));

    win.set_footer_right(ss(format!("{} · 采集于 {} · MIT", if is_laptop { "笔记本" } else { "台式机" }, p.collected_at)));
    apply_detail_category(win, p, win.get_detail_category());
}

pub fn apply_detail_category(win: &AppWindow, p: &HardwareProfile, cat: i32) {
    win.set_has_secondary(false);
    win.set_secondary_rows(ModelRc::default());
    win.set_memory_slots(ModelRc::default());

    let (title, sub, rows) = match cat {
        0 => (
            "处理器规格",
            "CPUID 与系统拓扑",
            vec![
                row("型号", &p.cpu.model, false),
                row("厂商 / 架构", format!("{} / {}", p.cpu.vendor, p.cpu.architecture), false),
                row("插槽封装", &p.cpu.socket, true),
                row("核心 / 线程", format!("{} 核 / {} 线程", p.cpu.physical_cores, p.cpu.logical_threads), false),
                row("基础 / 最大频率", format!("{:.2} GHz / {:.2} GHz", p.cpu.base_clock_ghz, p.cpu.boost_clock_ghz), true),
                row("L2 / L3 缓存", format!("{:.1} MB / {:.1} MB", p.cpu.l2_cache_mb, p.cpu.l3_cache_mb), true),
            ],
        ),
        1 => {
            if p.gpus.len() > 1 {
                let g1 = &p.gpus[1];
                win.set_has_secondary(true);
                win.set_secondary_title(ss(&g1.model));
                win.set_secondary_subtitle(ss(if g1.kind == "discrete" { "独立显卡" } else { "集成核显" }));
                win.set_secondary_rows(ModelRc::from(Rc::new(VecModel::from(gpu_rows(g1)))));
            }
            if let Some(g0) = p.gpus.first() {
                (g0.model.as_str(), if g0.kind == "discrete" { "独立显卡 · DXGI 主适配器" } else { "集成核显" }, gpu_rows(g0))
            } else {
                ("显卡信息", "", Vec::new())
            }
        }
        2 => {
            let slots: Vec<MemorySlotItem> = p.memory.modules.iter().take(4).map(|m| {
                MemorySlotItem {
                    slot_label: ss(&m.slot_label),
                    occupied: m.occupied,
                    badge: ss(if m.occupied { format!("{} GB", m.capacity_gb.unwrap_or(0)) } else { "空槽".to_string() }),
                    line1: ss(if m.occupied { m.manufacturer.clone().unwrap_or_else(|| "内存模块".to_string()) } else { "可用于扩容升级".to_string() }),
                    line2: ss(m.part_number.clone().unwrap_or_default()),
                    line3: ss(m.current_speed_mt.map(|s| format!("{s} MT/s")).unwrap_or_default()),
                }
            }).collect();
            win.set_memory_slots(ModelRc::from(Rc::new(VecModel::from(slots))));
            (
                "内存控制器摘要",
                "SMBIOS Type 16 / 17",
                vec![
                    row("总容量 / 类型", format!("{} GB {}", p.memory.total_gb, p.memory.r#type), false),
                    row("通道模式", if p.memory.channel_mode == "dual" { "双通道" } else { "单通道" }, false),
                    row("运行 / 标称频率", format!("{} MT/s / {} MT/s", p.memory.current_speed_mt, p.memory.rated_speed_mt), true),
                    row("插槽占用", format!("{} / {}（{}）", p.memory.slots_used, p.memory.slots_total, p.expansion.memory_form_factor), true),
                ],
            )
        }
        3 => {
            if p.storage.len() > 1 {
                let d1 = &p.storage[1];
                win.set_has_secondary(true);
                win.set_secondary_title(ss(&d1.model));
                win.set_secondary_subtitle(ss(format!("{} · {}", d1.interface_type, d1.protocol)));
                win.set_secondary_rows(ModelRc::from(Rc::new(VecModel::from(disk_rows(d1)))));
            }
            if let Some(d0) = p.storage.first() {
                (d0.model.as_str(), "系统盘 · Storage WMI / SMART", disk_rows(d0))
            } else {
                ("存储设备", "", Vec::new())
            }
        }
        4 => {
            if let Some(d) = p.displays.first() {
                (
                    d.name.as_str(),
                    "显示器与显示模式",
                    vec![
                        row("分辨率", &d.resolution, true),
                        row("当前 / 最大刷新率", format!("{} Hz / {} Hz", d.current_refresh_hz, d.max_refresh_hz), true),
                        row("面板类型", &d.panel_type, false),
                        row("色深", format!("{}-bit", d.color_depth_bits), true),
                    ],
                )
            } else {
                ("显示器", "", Vec::new())
            }
        }
        5 => (
            "主板与固件",
            "SMBIOS Type 0 / 2",
            vec![
                row("主板厂商", &p.motherboard.manufacturer, false),
                row("主板型号", &p.motherboard.model, false),
                row("BIOS 版本", &p.motherboard.bios_version, true),
                row("BIOS 日期", &p.motherboard.bios_date, true),
                row("引导模式", &p.motherboard.boot_mode, true),
                row("安全启动", if p.motherboard.secure_boot { "已开启" } else { "未开启" }, false),
            ],
        ),
        6 => (
            "网络与扩展",
            "SMBIOS Type 9 / 网卡 / 音频",
            vec![
                row(&p.identity.source_label, format!("{} {} ({})", p.identity.brand, p.identity.model, p.identity.sku_or_spec), false),
                row("内存形态与空槽", format!("{} · 空余 {} 槽", p.expansion.memory_form_factor, p.expansion.free_memory_slots), false),
                row("M.2 盘位规格", &p.expansion.m2_spec_note, false),
                row("空余 PCIe 槽位", format!("{} 个", p.expansion.free_pcie_slots), true),
                row("活动物理网卡", &p.expansion.network_adapter, false),
                row("音频设备", &p.expansion.audio_codec, false),
            ],
        ),
        7 => {
            if let Some(b) = &p.battery {
                (
                    "电池与供电",
                    "Windows Battery WMI / Power API",
                    vec![
                        row("设计容量", format!("{:.1} Wh", b.design_capacity_wh), true),
                        row("当前满充容量", format!("{:.1} Wh", b.full_charge_capacity_wh), true),
                        row("容量保持率", format!("{}%", b.health_percent), true),
                        row("循环次数", format!("{} 次", b.cycle_count), true),
                    ],
                )
            } else {
                ("电池与供电", "当前为无电池台式机", Vec::new())
            }
        }
        _ => (
            "操作系统环境",
            "Windows Registry / sysinfo",
            vec![
                row("系统", format!("{} {}", p.os.name, p.os.edition), false),
                row("内部版本", &p.os.build, true),
                row("架构", &p.os.kernel_arch, true),
                row("主机名", &p.os.hostname, true),
                row("电源计划", &p.os.power_plan, false),
                row("运行时长", &p.os.uptime_label, false),
            ],
        ),
    };

    win.set_primary_title(ss(title));
    win.set_primary_subtitle(ss(sub));
    win.set_primary_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
}

fn gpu_rows(g: &crate::models::GpuSpec) -> Vec<SpecRow> {
    vec![
        row("制造商", &g.vendor, false),
        row("显存", format!("{:.1} GB {}", g.vram_gb, g.vram_type), true),
        row("链路", &g.pcie_current, true),
        row("驱动版本", &g.driver_version, true),
        row("DirectX", &g.direct_x_level, true),
    ]
}

fn disk_rows(d: &crate::models::StorageSpec) -> Vec<SpecRow> {
    vec![
        row("容量 / 已用", format!("{} GB / {} GB", d.used_gb, d.capacity_gb), true),
        row("协议 / 接口", format!("{} · {}", d.interface_type, d.protocol), true),
        row("SMART 寿命", format!("{}%", d.health_percent), true),
        row("通电时间", format!("{} 小时", format_thousands(d.power_on_hours as u32)), true),
        row("温度", d.temperature_c.map(|t| format!("{t} °C")).unwrap_or_else(|| "--".to_string()), true),
        row("固件版本", &d.firmware, true),
    ]
}

pub fn apply_benchmark_to_ui(win: &AppWindow, res: &XScoreResult) {
    win.set_bench_has_result(true);
    win.set_bench_total_text(ss(format_thousands(res.total_score)));
    win.set_bench_tier_text(ss(format!("{} · {}", res.tier, res.tier_label)));
    let tone = if res.tier == "S+" || res.tier == "S" {
        0
    } else if res.tier == "A+" || res.tier == "A" {
        1
    } else {
        2
    };
    win.set_bench_tier_tone(tone);
    win.set_bench_positioning(ss(&res.positioning));
    win.set_bench_breakdown(ss(format!(
        "基准线 10,000（i5-13400 + RTX 4060）· 算术 {} / 几何 {}",
        format_thousands(res.arith_score),
        format_thousands(res.geom_score),
    )));

    let subs: Vec<BenchSubItem> = res.sub_scores.iter().map(|s| {
        let t = if s.score >= 13000 { 0 } else if s.score >= 8500 { 1 } else { 2 };
        BenchSubItem {
            label: ss(s.label),
            weight: ss(format!("{}%", s.weight_pct)),
            score_text: ss(format_thousands(s.score)),
            score_val: (s.score as f32 / 25000.0).clamp(0.0, 1.0),
            primary_metric: ss(&s.primary_metric),
            secondary_metric: ss(&s.secondary_metric),
            ref_label: ss(s.ref_label),
            ref_note: ss(&s.ref_note),
            ref_positive: s.ref_positive,
            tier_tone: t,
        }
    }).collect();
    win.set_bench_sub_scores(ModelRc::from(Rc::new(VecModel::from(subs))));

    let wls: Vec<WorkloadItem> = res.workloads.iter().map(|w| WorkloadItem {
        label: ss(w.label),
        tier_label: ss(w.tier_label),
        tone: w.tone,
        summary: ss(w.summary),
    }).collect();
    win.set_bench_workloads(ModelRc::from(Rc::new(VecModel::from(wls))));
}

pub fn build_markdown_report(p: &HardwareProfile, bench: Option<&XScoreResult>) -> String {
    let mut lines = vec![
        format!("# {} {} — X-Spec（窗明几净）硬件报告", p.identity.brand, p.identity.model),
        String::new(),
        format!("- {}：{} {} ({})", p.identity.source_label, p.identity.brand, p.identity.model, p.identity.sku_or_spec),
        format!("- 设备形态：{}", if p.category == "laptop" { "笔记本" } else { "台式机" }),
        format!("- 操作系统：{} {} (Build {})", p.os.name, p.os.edition, p.os.build),
        format!("- 采集时间：{}", p.collected_at),
        String::new(),
        "## 核心配置".to_string(),
        String::new(),
        format!("- CPU：{} ({}C / {}T)", p.cpu.model, p.cpu.physical_cores, p.cpu.logical_threads),
        format!("- 内存：{} GB {} ({})", p.memory.total_gb, p.memory.r#type, p.expansion.memory_form_factor),
        format!("- 主板：{} {} (BIOS {})", p.motherboard.manufacturer, p.motherboard.model, p.motherboard.bios_version),
        format!("- 网卡：{}", p.expansion.network_adapter),
    ];
    if let Some(res) = bench {
        lines.push(String::new());
        lines.push(format!("## X-Score v1 跑分：{}（{} · {}）", format_thousands(res.total_score), res.tier, res.tier_label));
    }
    lines.join("\n")
}
