#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_state;
mod benchmark;
mod chart;
mod collectors;
mod error;
mod models;
mod prefs;
mod sensors;
mod shots;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use app_state::{apply_benchmark_to_ui, apply_detail_category, apply_profile_to_ui, build_markdown_report};
use benchmark::{build_xscore_result, format_battle_report, run_native_benchmark, XScoreResult};
use chart::render_sparkline;
use models::HardwareProfile;
use prefs::{load_prefs, save_prefs, UiPrefs};
use sensors::VitalsMonitor;
use slint::{ComponentHandle, SharedString, Timer, TimerMode};

slint::include_modules!();

fn copy_text(text: &str) -> bool {
    arboard::Clipboard::new()
        .and_then(|mut cb| cb.set_text(text.to_string()))
        .is_ok()
}

fn show_toast(win: &AppWindow, msg: &str) {
    win.set_toast_text(SharedString::from(msg));
    win.set_toast_visible(true);
    let weak = win.as_weak();
    Timer::single_shot(Duration::from_millis(2200), move || {
        if let Some(w) = weak.upgrade() {
            w.set_toast_visible(false);
        }
    });
}

fn refresh_vitals_charts(win: &AppWindow, cpu_hist: &[f32], dark: bool, accent_rgb: [u8; 3]) {
    let bg = if dark { [27, 31, 39] } else { [242, 244, 247] };
    win.set_cpu_usage_chart(render_sparkline(cpu_hist, 0.0, 100.0, accent_rgb, bg, 280, 62));
}

fn accent_rgb(brand_index: i32, dark: bool) -> [u8; 3] {
    match (brand_index, dark) {
        (0, false) => [2, 132, 199],
        (0, true) => [56, 189, 248],
        (1, false) => [30, 41, 59],
        (1, true) => [226, 232, 240],
        (2, false) => [15, 118, 110],
        (2, true) => [45, 212, 191],
        (_, false) => [24, 24, 27],
        (_, true) => [244, 244, 245],
    }
}

fn run_dump_shots(dir: PathBuf) -> Result<(), String> {
    let _ = std::fs::create_dir_all(&dir);
    let handle = shots::init_headless_platform().map_err(|e| e.to_string())?;
    let ui = AppWindow::new().map_err(|e| e.to_string())?;
    let profile = collectors::collect_hardware_profile();
    let theme = ui.global::<Theme>();
    theme.set_dark(false);
    theme.set_brand_index(0);
    ui.set_is_elevated(collectors::is_process_elevated());
    ui.set_runtime_label(SharedString::from("管理员权限 · 原生 Slint · 离屏验收"));
    apply_profile_to_ui(&ui, &profile);

    // Sample preview benchmark for shot
    let sample = build_xscore_result(
        2150, "示例基准".to_string(), 14800, "16T · 示例".to_string(),
        56.0, 72.0, profile.memory.r#type.clone(), 6200, 5400, 82, 16500, "独显参考",
    );
    apply_benchmark_to_ui(&ui, &sample);

    // Vitals preview curve
    let hist: Vec<f32> = vec![14.0, 18.0, 15.0, 22.0, 19.0, 26.0, 21.0, 17.0, 20.0, 24.0, 18.0, 16.0];
    ui.set_cpu_usage_text(SharedString::from("16"));
    ui.set_cpu_clock_text(SharedString::from(format!("主频 {:.2} GHz", profile.cpu.base_clock_ghz)));
    ui.set_mem_vitals_text(SharedString::from(format!("12.4 / {} GB (39%)", profile.memory.total_gb)));
    ui.set_mem_vitals_ratio(0.39);
    refresh_vitals_charts(&ui, &hist, false, accent_rgb(0, false));

    // Light 1080x720 Overview
    ui.set_active_tab(0);
    handle.capture_png(&dir.join("01-overview-1080-light.png"), 1080, 720)?;

    // Light 960x640 Overview
    handle.capture_png(&dir.join("02-overview-960-light.png"), 960, 640)?;

    // Dark 960x640 Overview
    theme.set_dark(true);
    refresh_vitals_charts(&ui, &hist, true, accent_rgb(0, true));
    handle.capture_png(&dir.join("03-overview-960-dark.png"), 960, 640)?;

    // Light 1080x720 Details (Memory)
    theme.set_dark(false);
    refresh_vitals_charts(&ui, &hist, false, accent_rgb(0, false));
    ui.set_active_tab(1);
    ui.set_detail_category(2);
    apply_detail_category(&ui, &profile, 2);
    handle.capture_png(&dir.join("04-details-mem-1080.png"), 1080, 720)?;

    // Light 960x640 Benchmark
    ui.set_active_tab(2);
    handle.capture_png(&dir.join("05-benchmark-960.png"), 960, 640)?;

    // Light 960x640 Vitals
    ui.set_active_tab(3);
    handle.capture_png(&dir.join("06-vitals-960.png"), 960, 640)?;

    // Settings Modal
    ui.set_active_tab(0);
    ui.set_show_settings(true);
    handle.capture_png(&dir.join("07-settings-modal.png"), 1080, 720)?;
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--dump-shots") {
        let dir = args.get(pos + 1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("shots"));
        if let Err(err) = run_dump_shots(dir) {
            eprintln!("dump-shots failed: {err}");
            std::process::exit(1);
        }
        return;
    }

    let Ok(ui) = AppWindow::new() else {
        return;
    };

    let prefs = Rc::new(RefCell::new(load_prefs()));
    {
        let p = prefs.borrow();
        let theme = ui.global::<Theme>();
        theme.set_dark(p.dark_mode);
        theme.set_brand_index(p.brand_index);
    }

    let elevated = collectors::is_process_elevated();
    ui.set_is_elevated(elevated);
    ui.set_version_text(SharedString::from(format!("v{}", env!("CARGO_PKG_VERSION"))));
    ui.set_runtime_label(SharedString::from(if elevated {
        format!("管理员权限 · 原生采集 · v{}", env!("CARGO_PKG_VERSION"))
    } else {
        format!("非管理员权限 · v{}", env!("CARGO_PKG_VERSION"))
    }));

    let profile_cell: Rc<RefCell<Option<HardwareProfile>>> = Rc::new(RefCell::new(None));
    let bench_cell: Rc<RefCell<Option<XScoreResult>>> = Rc::new(RefCell::new(None));
    let cpu_hist: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(vec![0.0; 24]));
    let monitor = Rc::new(VitalsMonitor::default());
    let stress_flag = Arc::new(AtomicBool::new(false));
    let stress_sec: Rc<RefCell<u32>> = Rc::new(RefCell::new(0));
    let stress_min_ghz: Rc<RefCell<f64>> = Rc::new(RefCell::new(99.0));

    let trigger_refresh = {
        let weak = ui.as_weak();
        let pcell = profile_cell.clone();
        let (tx, rx) = std::sync::mpsc::channel::<HardwareProfile>();
        let rx = Rc::new(RefCell::new(rx));
        let poll_timer = Rc::new(Timer::default());
        let weak_poll = weak.clone();
        let pcell_poll = pcell.clone();
        let rx_poll = rx.clone();
        let pt_handle = poll_timer.clone();
        poll_timer.start(TimerMode::Repeated, Duration::from_millis(120), move || {
            let _ = &pt_handle;
            if let Ok(p) = rx_poll.borrow().try_recv() {
                *pcell_poll.borrow_mut() = Some(p.clone());
                if let Some(w) = weak_poll.upgrade() {
                    apply_profile_to_ui(&w, &p);
                    w.set_scanning(false);
                }
            }
        });
        std::mem::forget(poll_timer);
        move |show_msg: bool| {
            if let Some(w) = weak.upgrade() {
                w.set_scanning(true);
                if show_msg {
                    show_toast(&w, "正在重新采集本机硬件…");
                }
            }
            let tx_bg = tx.clone();
            std::thread::spawn(move || {
                let p = collectors::collect_hardware_profile();
                let _ = tx_bg.send(p);
            });
        }
    };
    trigger_refresh(false);

    // Callbacks
    {
        let weak = ui.as_weak();
        let pcell = profile_cell.clone();
        ui.on_copy_identity(move || {
            let text = pcell.borrow().as_ref().map(|p| {
                format!("{} {} ({})", p.identity.brand, p.identity.model, p.identity.sku_or_spec)
            });
            if let (Some(t), Some(w)) = (text, weak.upgrade()) {
                if copy_text(&t) {
                    show_toast(&w, "已复制型号到剪贴板");
                }
            }
        });
    }

    {
        let tr = trigger_refresh.clone();
        ui.on_refresh_hardware(move || tr(true));
    }

    {
        let weak = ui.as_weak();
        let pcell = profile_cell.clone();
        ui.on_select_detail_category(move |cat| {
            if let (Some(w), Some(p)) = (weak.upgrade(), pcell.borrow().as_ref()) {
                apply_detail_category(&w, p, cat);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_copy_detail_section(move |idx| {
            use slint::Model;
            let Some(w) = weak.upgrade() else { return };
            let (title, rows) = if idx == 0 {
                (w.get_primary_title(), w.get_primary_rows())
            } else {
                (w.get_secondary_title(), w.get_secondary_rows())
            };
            let mut lines = vec![format!("## {title}")];
            for r in rows.iter() {
                lines.push(format!("- {}：{}", r.label, r.value));
            }
            if copy_text(&lines.join("\n")) {
                show_toast(&w, "已复制当前规格分组");
            }
        });
    }

    // Theme & Brand persistence
    {
        let weak = ui.as_weak();
        let prefs = prefs.clone();
        let hist = cpu_hist.clone();
        ui.on_theme_changed(move |dark| {
            if let Some(w) = weak.upgrade() {
                let brand = {
                    let mut p = prefs.borrow_mut();
                    p.dark_mode = dark;
                    save_prefs(&UiPrefs { dark_mode: p.dark_mode, brand_index: p.brand_index });
                    p.brand_index
                };
                w.global::<Theme>().set_dark(dark);
                refresh_vitals_charts(&w, &hist.borrow(), dark, accent_rgb(brand, dark));
            }
        });
    }

    {
        let weak = ui.as_weak();
        let prefs = prefs.clone();
        let hist = cpu_hist.clone();
        ui.on_brand_changed(move |idx| {
            if let Some(w) = weak.upgrade() {
                let dark = {
                    let mut p = prefs.borrow_mut();
                    p.brand_index = idx.clamp(0, 3);
                    save_prefs(&UiPrefs { dark_mode: p.dark_mode, brand_index: p.brand_index });
                    p.dark_mode
                };
                w.global::<Theme>().set_brand_index(idx.clamp(0, 3));
                refresh_vitals_charts(&w, &hist.borrow(), dark, accent_rgb(idx, dark));
                show_toast(&w, "已切换应用图标与主色调");
            }
        });
    }

    // Native Benchmark Runner
    {
        let weak = ui.as_weak();
        let pcell = profile_cell.clone();
        let bcell = bench_cell.clone();
        let (btx, brx) = std::sync::mpsc::channel::<XScoreResult>();
        let brx = Rc::new(RefCell::new(brx));
        let btimer = Timer::default();
        let weak_b = weak.clone();
        let bcell_p = bcell.clone();
        btimer.start(TimerMode::Repeated, Duration::from_millis(120), move || {
            if let Ok(res) = brx.borrow().try_recv() {
                *bcell_p.borrow_mut() = Some(res.clone());
                if let Some(w) = weak_b.upgrade() {
                    apply_benchmark_to_ui(&w, &res);
                    w.set_bench_running(false);
                    show_toast(&w, &format!("跑分完成：{}（{}）", benchmark::format_thousands(res.total_score), res.tier));
                }
            }
        });

        ui.on_run_benchmark(move || {
            let Some(p) = pcell.borrow().clone() else { return };
            if let Some(w) = weak.upgrade() {
                w.set_bench_running(true);
                w.set_bench_progress(0.05);
                w.set_bench_stage_text(SharedString::from("准备执行真实本机基准测试…"));
            }
            let weak_prog = weak.clone();
            let tx_res = btx.clone();
            std::thread::spawn(move || {
                let res = run_native_benchmark(&p, |pct, label| {
                    let wp = weak_prog.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(w) = wp.upgrade() {
                            w.set_bench_progress(pct);
                            w.set_bench_stage_text(SharedString::from(label));
                        }
                    });
                });
                let _ = tx_res.send(res);
            });
        });
        std::mem::forget(btimer);
    }

    {
        let weak = ui.as_weak();
        let pcell = profile_cell.clone();
        let bcell = bench_cell.clone();
        ui.on_copy_battle_report(move || {
            if let (Some(w), Some(p), Some(r)) = (weak.upgrade(), pcell.borrow().as_ref(), bcell.borrow().as_ref()) {
                if copy_text(&format_battle_report(p, r)) {
                    show_toast(&w, "战绩已复制，可直接发给朋友对比");
                }
            } else if let Some(w) = weak.upgrade() {
                show_toast(&w, "请先运行一次快速跑分");
            }
        });
    }

    {
        let weak = ui.as_weak();
        let pcell = profile_cell.clone();
        let bcell = bench_cell.clone();
        ui.on_copy_markdown(move || {
            if let (Some(w), Some(p)) = (weak.upgrade(), pcell.borrow().as_ref()) {
                let md = build_markdown_report(p, bcell.borrow().as_ref());
                if copy_text(&md) {
                    show_toast(&w, "Markdown 硬件报告已复制");
                }
            }
        });
    }

    // 30s Real CPU Stress Toggle
    {
        let weak = ui.as_weak();
        let flag = stress_flag.clone();
        let sec = stress_sec.clone();
        let min_ghz = stress_min_ghz.clone();
        ui.on_toggle_stress(move || {
            let running = flag.load(Ordering::Relaxed);
            if running {
                flag.store(false, Ordering::Relaxed);
                if let Some(w) = weak.upgrade() {
                    w.set_stress_running(false);
                    w.set_stress_btn_text(SharedString::from("开始 30s 压测"));
                    show_toast(&w, "已停止散热压测");
                }
            } else {
                flag.store(true, Ordering::Relaxed);
                *sec.borrow_mut() = 0;
                *min_ghz.borrow_mut() = 99.0;
                if let Some(w) = weak.upgrade() {
                    w.set_stress_running(true);
                    w.set_stress_progress(0.0);
                    w.set_stress_tone(0);
                    w.set_stress_title(SharedString::from("正在施加真实 CPU 多线程负载…"));
                    w.set_stress_detail(SharedString::from("观察 30 秒持续主频稳定性。"));
                    w.set_stress_btn_text(SharedString::from("停止压测"));
                    show_toast(&w, "已开始 30 秒散热压测");
                }
                let f_bg = flag.clone();
                let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(16);
                for i in 0..threads {
                    let fb = f_bg.clone();
                    std::thread::spawn(move || {
                        let mut x = (i as u64).wrapping_add(17);
                        while fb.load(Ordering::Relaxed) {
                            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                            std::hint::black_box(x);
                        }
                    });
                }
            }
        });
    }

    // 1s Live Vitals Timer
    let vtimer = Timer::default();
    {
        let weak = ui.as_weak();
        let mon = monitor.clone();
        let hist = cpu_hist.clone();
        let prefs = prefs.clone();
        let flag = stress_flag.clone();
        let sec = stress_sec.clone();
        let min_ghz = stress_min_ghz.clone();
        vtimer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
            let (Some(w), Ok(sample)) = (weak.upgrade(), mon.sample()) else {
                return;
            };
            let (dark, brand) = {
                let p = prefs.borrow();
                (p.dark_mode, p.brand_index)
            };
            {
                let mut h = hist.borrow_mut();
                h.push(sample.cpu_usage_pct as f32);
                if h.len() > 36 {
                    h.remove(0);
                }
                refresh_vitals_charts(&w, &h, dark, accent_rgb(brand, dark));
            }
            w.set_cpu_usage_text(SharedString::from(sample.cpu_usage_pct.to_string()));
            w.set_cpu_clock_text(SharedString::from(format!("主频 {:.2} GHz", sample.cpu_clock_ghz)));
            let total_gb = (sample.memory_used_gb / (sample.memory_usage_pct.max(1) as f64 / 100.0)).round();
            w.set_mem_vitals_text(SharedString::from(format!("{:.1} / {:.0} GB ({}%)", sample.memory_used_gb, total_gb, sample.memory_usage_pct)));
            w.set_mem_vitals_ratio(sample.memory_usage_pct as f32 / 100.0);

            if flag.load(Ordering::Relaxed) {
                let s = {
                    let mut sc = sec.borrow_mut();
                    *sc += 1;
                    *sc
                };
                if sample.cpu_clock_ghz > 0.0 {
                    let mut mg = min_ghz.borrow_mut();
                    if sample.cpu_clock_ghz < *mg {
                        *mg = sample.cpu_clock_ghz;
                    }
                }
                let mg_val = *min_ghz.borrow();
                w.set_stress_progress((s as f32 / 30.0).clamp(0.0, 1.0));
                w.set_stress_btn_text(SharedString::from(format!("停止 ({s}/30s)")));
                if mg_val < 50.0 {
                    w.set_stress_clock_stat(SharedString::from(format!("{mg_val:.2} GHz")));
                }
                if s >= 30 {
                    flag.store(false, Ordering::Relaxed);
                    w.set_stress_running(false);
                    w.set_stress_btn_text(SharedString::from("重新压测"));
                    w.set_stress_tone(1);
                    w.set_stress_title(SharedString::from("30 秒散热压测已完成"));
                    w.set_stress_detail(SharedString::from("持续负载主频已记录，可结合风扇噪音判断散热状态。"));
                    show_toast(&w, "30 秒散热压测已完成");
                }
            }
        });
    }

    let _ = ui.run();
    stress_flag.store(false, Ordering::Relaxed);
}
