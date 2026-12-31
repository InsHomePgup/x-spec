use crate::models::DisplaySpec;

#[cfg_attr(not(test), allow(dead_code))]
pub fn parse_edid_basic(edid: &[u8]) -> Option<(String, f64)> {
    if edid.len() < 128 {
        return None;
    }
    // Physical dimensions in cm (bytes 21, 22)
    let width_cm = edid[21] as f64;
    let height_cm = edid[22] as f64;
    let inches = if width_cm > 0.0 && height_cm > 0.0 {
        let diag_cm = (width_cm * width_cm + height_cm * height_cm).sqrt();
        (diag_cm / 2.54 * 10.0).round() / 10.0
    } else {
        0.0
    };

    // Monitor name descriptor (tag 0xFC) in bytes 54..126
    let mut name = String::new();
    for offset in [54usize, 72, 90, 108] {
        let block = &edid[offset..offset + 18];
        if block[0] == 0 && block[1] == 0 && block[2] == 0 && block[3] == 0xFC {
            name = String::from_utf8_lossy(&block[5..18])
                .trim_matches(|c: char| c == '\n' || c == '\r' || c == '\0' || c.is_whitespace())
                .to_string();
            break;
        }
    }
    Some((name, inches))
}

#[cfg(target_os = "windows")]
pub fn collect_displays() -> Vec<DisplaySpec> {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, EnumDisplaySettingsExW, DEVMODEW, DISPLAY_DEVICEW,
        DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICE_PRIMARY_DEVICE, ENUM_CURRENT_SETTINGS,
        ENUM_DISPLAY_SETTINGS_FLAGS,
    };

    let mut out = Vec::new();
    unsafe {
        let mut dev_idx = 0u32;
        loop {
            let mut dd = DISPLAY_DEVICEW {
                cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            if !EnumDisplayDevicesW(PCWSTR::null(), dev_idx, &mut dd, 0).as_bool() {
                break;
            }
            dev_idx += 1;
            if (dd.StateFlags & DISPLAY_DEVICE_ACTIVE) == 0 {
                continue;
            }
            let is_primary = (dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE) != 0;

            let mut dm = DEVMODEW {
                dmSize: std::mem::size_of::<DEVMODEW>() as u16,
                ..Default::default()
            };
            if !EnumDisplaySettingsExW(
                PCWSTR(dd.DeviceName.as_ptr()),
                ENUM_CURRENT_SETTINGS,
                &mut dm,
                ENUM_DISPLAY_SETTINGS_FLAGS(0),
            )
            .as_bool()
            {
                continue;
            }
            let cur_w = dm.dmPelsWidth;
            let cur_h = dm.dmPelsHeight;
            let cur_hz = dm.dmDisplayFrequency;

            // Enumerate modes to find max supported refresh rate at current resolution
            let mut max_hz = cur_hz;
            let mut mode_idx = 0u32;
            while EnumDisplaySettingsExW(
                PCWSTR(dd.DeviceName.as_ptr()),
                windows::Win32::Graphics::Gdi::ENUM_DISPLAY_SETTINGS_MODE(mode_idx),
                &mut dm,
                ENUM_DISPLAY_SETTINGS_FLAGS(0),
            )
            .as_bool()
            {
                mode_idx += 1;
                if dm.dmPelsWidth == cur_w && dm.dmPelsHeight == cur_h && dm.dmDisplayFrequency > max_hz {
                    max_hz = dm.dmDisplayFrequency;
                }
                if mode_idx > 2048 {
                    break;
                }
            }

            let mut mon_dd = DISPLAY_DEVICEW {
                cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            let mon_name = if EnumDisplayDevicesW(PCWSTR(dd.DeviceName.as_ptr()), 0, &mut mon_dd, 0).as_bool() {
                let end = mon_dd.DeviceString.iter().position(|&c| c == 0).unwrap_or(mon_dd.DeviceString.len());
                let s = String::from_utf16_lossy(&mon_dd.DeviceString[..end]).trim().to_string();
                if s.is_empty() { format!("显示器 {}", out.len() + 1) } else { s }
            } else {
                format!("显示器 {}", out.len() + 1)
            };

            out.push(DisplaySpec {
                name: mon_name,
                panel_model: "EDID".to_string(),
                size_inches: 0.0,
                resolution: format!("{cur_w} × {cur_h}"),
                current_refresh_hz: cur_hz,
                max_refresh_hz: max_hz,
                panel_type: "IPS".to_string(),
                color_depth_bits: 8,
                hdr_supported: false,
                is_primary,
            });
        }
    }

    if out.is_empty() {
        out.push(DisplaySpec {
            name: "默认显示器".to_string(),
            panel_model: "--".to_string(),
            size_inches: 0.0,
            resolution: "--".to_string(),
            current_refresh_hz: 60,
            max_refresh_hz: 60,
            panel_type: "IPS".to_string(),
            color_depth_bits: 8,
            hdr_supported: false,
            is_primary: true,
        });
    }
    out
}

#[cfg(not(target_os = "windows"))]
pub fn collect_displays() -> Vec<DisplaySpec> {
    vec![DisplaySpec {
        name: "Non-Windows Display".to_string(),
        panel_model: "--".to_string(),
        size_inches: 0.0,
        resolution: "1920 × 1080".to_string(),
        current_refresh_hz: 60,
        max_refresh_hz: 60,
        panel_type: "IPS".to_string(),
        color_depth_bits: 8,
        hdr_supported: false,
        is_primary: true,
    }]
}
