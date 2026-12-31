use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct UiPrefs {
    pub dark_mode: bool,
    pub brand_index: i32,
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            dark_mode: false,
            brand_index: 0,
        }
    }
}

fn prefs_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA")?;
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").into_os_string()))?;
    Some(PathBuf::from(base).join("X-Spec").join("prefs.ini"))
}

pub fn load_prefs() -> UiPrefs {
    let mut prefs = UiPrefs::default();
    let Some(path) = prefs_path() else {
        return prefs;
    };
    let Ok(text) = fs::read_to_string(path) else {
        return prefs;
    };
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "dark_mode" => prefs.dark_mode = v.trim() == "true",
                "brand_index" => {
                    if let Ok(idx) = v.trim().parse::<i32>() {
                        prefs.brand_index = idx.clamp(0, 3);
                    }
                }
                _ => {}
            }
        }
    }
    prefs
}

pub fn save_prefs(prefs: &UiPrefs) {
    let Some(path) = prefs_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let content = format!(
        "dark_mode={}\nbrand_index={}\n",
        prefs.dark_mode,
        prefs.brand_index.clamp(0, 3)
    );
    let _ = fs::write(path, content);
}
