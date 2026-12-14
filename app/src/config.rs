//! Runtime configuration. See `rust/DECISIONS.md` ADR-011.
//!
//! Order: environment variables win, then `config.json` in the OS config directory, then
//! the compiled defaults below. Only the anon/publishable key is ever used by the app.

#[cfg(not(target_os = "android"))]
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const DEFAULT_URL: &str = "https://ulscxfhztlbxgpbsaxdr.supabase.co";

/// Fill this in locally or, better, use `SITUBA_SUPABASE_ANON_KEY` / `config.json`.
pub const DEFAULT_ANON_KEY: &str = "sb_publishable_V38W8tVmr-LayYZcBbYnQw_T_C2kygs";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub url: String,
    pub anon_key: String,
}

impl Config {
    pub fn is_ready(&self) -> bool {
        let url = self.url.trim();
        (url.starts_with("https://") || url.starts_with("http://"))
            && url.len() > 8
            && !self.anon_key.trim().is_empty()
    }

    pub fn url_or_default(&self) -> String {
        if self.url.trim().is_empty() {
            DEFAULT_URL.to_string()
        } else {
            self.url.trim().to_string()
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct ConfigFile {
    url: String,
    anon_key: String,
}

pub fn load_config() -> Config {
    let mut config = Config {
        url: DEFAULT_URL.to_string(),
        anon_key: DEFAULT_ANON_KEY.to_string(),
    };

    if let Some(file) = read_config_file() {
        if !file.url.trim().is_empty() {
            config.url = file.url.trim().to_string();
        }
        if !file.anon_key.trim().is_empty() {
            config.anon_key = file.anon_key.trim().to_string();
        }
    }

    if let Ok(url) = std::env::var("SITUBA_SUPABASE_URL") {
        if !url.trim().is_empty() {
            config.url = url.trim().to_string();
        }
    }
    if let Ok(key) = std::env::var("SITUBA_SUPABASE_ANON_KEY") {
        if !key.trim().is_empty() {
            config.anon_key = key.trim().to_string();
        }
    }

    config
}

pub fn save_config(url: &str, anon_key: &str) -> Result<PathBuf, String> {
    let path = config_path().ok_or_else(|| "Folder konfigurasi tidak tersedia.".to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(&ConfigFile {
        url: url.trim().trim_end_matches('/').to_string(),
        anon_key: anon_key.trim().to_string(),
    })
    .map_err(|e| e.to_string())?;
    std::fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn config_path() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        return app_data_dir().map(|dir| dir.join("config.json"));
    }
    #[cfg(not(target_os = "android"))]
    {
        project_dirs().map(|dirs| dirs.config_dir().join("config.json"))
    }
}

pub fn session_path() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        return app_data_dir().map(|dir| dir.join("session.json"));
    }
    #[cfg(not(target_os = "android"))]
    {
        project_dirs().map(|dirs| dirs.config_dir().join("session.json"))
    }
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn app_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        return crate::android_bridge::files_dir().or_else(|| Some(std::env::temp_dir()));
    }
    #[cfg(not(target_os = "android"))]
    {
        project_dirs().map(|dirs| dirs.data_dir().to_path_buf())
    }
}

#[cfg(not(target_os = "android"))]
fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("id", "SITUBA", "SITUBA")
}

fn read_config_file() -> Option<ConfigFile> {
    let path = config_path()?;
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}
