#[cfg(target_os = "windows")]
use std::collections::HashMap;
#[cfg(target_os = "windows")]
use wmi::{COMLibrary, Variant, WMIConnection};

pub fn clean_str(s: &str) -> String {
    s.trim().to_string()
}

pub fn is_oem_placeholder(raw: &str) -> bool {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return true;
    }
    const PLACEHOLDERS: &[&str] = &[
        "to be filled by o.e.m.",
        "system product name",
        "system manufacturer",
        "default string",
        "invalid",
        "none",
        "not specified",
        "unknown",
        "o.e.m.",
        "x.x",
    ];
    PLACEHOLDERS.iter().any(|p| lower == *p || lower.contains("to be filled by o.e.m"))
}

pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days} 天 {hours:02} 小时")
    } else if hours > 0 {
        format!("{hours} 小时 {mins:02} 分")
    } else {
        format!("{mins} 分钟")
    }
}

#[cfg(target_os = "windows")]
pub fn open_wmi_namespace(namespace: &str) -> Option<WMIConnection> {
    let com = COMLibrary::new()
        .or_else(|_| COMLibrary::without_security())
        .ok()?;
    if namespace.eq_ignore_ascii_case("ROOT\\CIMV2") {
        WMIConnection::new(com).ok()
    } else {
        WMIConnection::with_namespace_path(namespace, com).ok()
    }
}

#[cfg(target_os = "windows")]
pub fn wmi_query_rows(namespace: &str, query: &str) -> Vec<HashMap<String, Variant>> {
    let Some(con) = open_wmi_namespace(namespace) else {
        return Vec::new();
    };
    con.raw_query(query).unwrap_or_default()
}

#[cfg(target_os = "windows")]
pub fn v_str(row: &HashMap<String, Variant>, key: &str) -> Option<String> {
    match row.get(key)? {
        Variant::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        Variant::I1(v) => Some(v.to_string()),
        Variant::I2(v) => Some(v.to_string()),
        Variant::I4(v) => Some(v.to_string()),
        Variant::I8(v) => Some(v.to_string()),
        Variant::UI1(v) => Some(v.to_string()),
        Variant::UI2(v) => Some(v.to_string()),
        Variant::UI4(v) => Some(v.to_string()),
        Variant::UI8(v) => Some(v.to_string()),
        _ => None,
    }
}

#[cfg(target_os = "windows")]
pub fn v_u64(row: &HashMap<String, Variant>, key: &str) -> Option<u64> {
    match row.get(key)? {
        Variant::UI1(v) => Some(*v as u64),
        Variant::UI2(v) => Some(*v as u64),
        Variant::UI4(v) => Some(*v as u64),
        Variant::UI8(v) => Some(*v),
        Variant::I1(v) if *v >= 0 => Some(*v as u64),
        Variant::I2(v) if *v >= 0 => Some(*v as u64),
        Variant::I4(v) if *v >= 0 => Some(*v as u64),
        Variant::I8(v) if *v >= 0 => Some(*v as u64),
        Variant::String(s) => s.trim().parse::<u64>().ok(),
        _ => None,
    }
}

#[cfg(target_os = "windows")]
pub fn v_u16_array(row: &HashMap<String, Variant>, key: &str) -> Vec<u64> {
    match row.get(key) {
        Some(Variant::Array(items)) => items
            .iter()
            .filter_map(|v| match v {
                Variant::UI1(x) => Some(*x as u64),
                Variant::UI2(x) => Some(*x as u64),
                Variant::UI4(x) => Some(*x as u64),
                Variant::I2(x) if *x >= 0 => Some(*x as u64),
                Variant::I4(x) if *x >= 0 => Some(*x as u64),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(target_os = "windows")]
pub fn v_bool(row: &HashMap<String, Variant>, key: &str) -> Option<bool> {
    match row.get(key)? {
        Variant::Bool(b) => Some(*b),
        Variant::UI1(v) => Some(*v != 0),
        Variant::UI2(v) => Some(*v != 0),
        Variant::UI4(v) => Some(*v != 0),
        _ => None,
    }
}
