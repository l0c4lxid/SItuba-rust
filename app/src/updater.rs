//! App-level update persistence, startup/periodic checks, and platform-native installation.

use dioxus::prelude::{ReadableExt, WritableExt};
use situba_core::updater::{
    check_for_update, current_platform_key, is_newer_version, DEFAULT_GITHUB_REPO,
};
use situba_core::{UpdateChannel, UpdateCheckResult, UpdateInfo};
use std::path::{Path, PathBuf};

use crate::config;
use crate::state::AppContext;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(target_os = "android")]
const PREFS_CHANNEL_KEY: &str = "update_channel";
#[cfg(target_os = "android")]
const PREFS_PENDING_UPDATE_KEY: &str = "pending_update_json";

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum InstallOutcome {
    Relaunching,
    AndroidInstallerLaunched,
    AndroidPermissionNeeded,
    OpenedInFileManager(String),
}

pub fn github_repo() -> String {
    std::env::var("SITUBA_UPDATE_REPO")
        .ok()
        .map(|s| s.trim().trim_matches('/').to_string())
        .filter(|s| !s.is_empty() && s.contains('/'))
        .unwrap_or_else(|| DEFAULT_GITHUB_REPO.to_string())
}

fn state_dir() -> Option<PathBuf> {
    config::session_path().and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

fn state_file(name: &str) -> Option<PathBuf> {
    state_dir().map(|dir| dir.join(name))
}

fn write_state(name: &str, content: &str) {
    let Some(path) = state_file(name) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, content);
}

fn remove_state(name: &str) {
    if let Some(path) = state_file(name) {
        let _ = std::fs::remove_file(path);
    }
}

pub fn load_update_channel() -> UpdateChannel {
    #[cfg(target_os = "android")]
    {
        if let Some(raw) = crate::android_bridge::prefs_get(PREFS_CHANNEL_KEY) {
            return UpdateChannel::parse_str(&raw);
        }
    }
    state_file("update_channel.txt")
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| UpdateChannel::parse_str(&s))
        .unwrap_or_default()
}

pub fn save_update_channel(channel: UpdateChannel) {
    #[cfg(target_os = "android")]
    {
        let _ = crate::android_bridge::prefs_set(PREFS_CHANNEL_KEY, channel.as_str());
    }
    write_state("update_channel.txt", channel.as_str());
}

pub fn load_cached_pending_update() -> Option<UpdateInfo> {
    let raw = {
        #[cfg(target_os = "android")]
        {
            crate::android_bridge::prefs_get(PREFS_PENDING_UPDATE_KEY).or_else(|| {
                state_file("pending_update.json").and_then(|p| std::fs::read_to_string(p).ok())
            })
        }
        #[cfg(not(target_os = "android"))]
        {
            state_file("pending_update.json").and_then(|p| std::fs::read_to_string(p).ok())
        }
    }?;

    let Ok(info) = serde_json::from_str::<UpdateInfo>(&raw) else {
        clear_cached_pending_update();
        return None;
    };

    match is_newer_version(APP_VERSION, &info.latest_version) {
        Ok(true) => Some(info),
        _ => {
            clear_cached_pending_update();
            None
        }
    }
}

pub fn save_cached_pending_update(info: &UpdateInfo) {
    if let Ok(json) = serde_json::to_string(info) {
        #[cfg(target_os = "android")]
        {
            let _ = crate::android_bridge::prefs_set(PREFS_PENDING_UPDATE_KEY, &json);
        }
        write_state("pending_update.json", &json);
    }
}

pub fn clear_cached_pending_update() {
    #[cfg(target_os = "android")]
    {
        crate::android_bridge::prefs_remove(PREFS_PENDING_UPDATE_KEY);
    }
    remove_state("pending_update.json");
}

pub fn updates_download_dir() -> Result<PathBuf, String> {
    #[cfg(target_os = "android")]
    let base = crate::android_bridge::cache_dir()
        .or_else(crate::android_bridge::files_dir)
        .ok_or_else(|| "Direktori cache Android tidak tersedia.".to_string())?;
    #[cfg(not(target_os = "android"))]
    let base = config::app_data_dir()
        .ok_or_else(|| "Direktori data aplikasi tidak tersedia.".to_string())?;

    let dir = base.join("updates");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Gagal membuat folder unduhan pembaruan: {e}"))?;
    Ok(dir)
}

pub fn cleanup_stale_update_files() {
    #[cfg(not(target_os = "android"))]
    if let Ok(exe) = std::env::current_exe() {
        let old_exe = PathBuf::from(format!("{}.old", exe.display()));
        if old_exe.exists() {
            let _ = std::fs::remove_file(old_exe);
        }
        let new_exe = PathBuf::from(format!("{}.new", exe.display()));
        if new_exe.exists() {
            let _ = std::fs::remove_file(new_exe);
        }
    }

    if load_cached_pending_update().is_none() {
        if let Ok(dir) = updates_download_dir() {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
    }
}

pub fn apply_downloaded_update(downloaded_path: &Path) -> Result<InstallOutcome, String> {
    if !downloaded_path.exists() {
        return Err("Berkas pembaruan yang diunduh tidak ditemukan.".to_string());
    }

    #[cfg(target_os = "android")]
    {
        use crate::android_bridge::{install_apk_file, AndroidInstallOutcome};
        return match install_apk_file(downloaded_path)? {
            AndroidInstallOutcome::LaunchedInstaller => Ok(InstallOutcome::AndroidInstallerLaunched),
            AndroidInstallOutcome::OpenedUnknownSourcesSettings => {
                Ok(InstallOutcome::AndroidPermissionNeeded)
            }
        };
    }

    #[cfg(target_os = "windows")]
    {
        let current_exe = std::env::current_exe()
            .map_err(|e| format!("Gagal menemukan lokasi executable saat ini: {e}"))?;
        let old_exe = PathBuf::from(format!("{}.old", current_exe.display()));
        if old_exe.exists() {
            let _ = std::fs::remove_file(&old_exe);
        }
        std::fs::rename(&current_exe, &old_exe)
            .map_err(|e| format!("Gagal memindahkan executable lama: {e}"))?;

        if let Err(copy_err) = std::fs::copy(downloaded_path, &current_exe) {
            let _ = std::fs::rename(&old_exe, &current_exe);
            return Err(format!("Gagal memasang binary baru: {copy_err}"));
        }

        std::process::Command::new(&current_exe)
            .spawn()
            .map_err(|e| format!("Gagal menjalankan versi baru: {e}"))?;

        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(250));
            std::process::exit(0);
        });
        return Ok(InstallOutcome::Relaunching);
    }

    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::PermissionsExt;
        let current_exe = std::env::current_exe()
            .map_err(|e| format!("Gagal menemukan lokasi executable saat ini: {e}"))?;
        let staged = PathBuf::from(format!("{}.new", current_exe.display()));
        std::fs::copy(downloaded_path, &staged)
            .map_err(|e| format!("Gagal menyalin binary baru: {e}"))?;
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("Gagal mengatur izin eksekusi binary baru: {e}"))?;
        std::fs::rename(&staged, &current_exe)
            .map_err(|e| format!("Gagal mengganti executable lama: {e}"))?;

        std::process::Command::new(&current_exe)
            .spawn()
            .map_err(|e| format!("Gagal menjalankan versi baru: {e}"))?;

        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(250));
            std::process::exit(0);
        });
        return Ok(InstallOutcome::Relaunching);
    }

    #[cfg(target_os = "macos")]
    {
        open::that(downloaded_path)
            .map_err(|e| format!("Gagal membuka berkas pembaruan macOS: {e}"))?;
        return Ok(InstallOutcome::OpenedInFileManager(
            downloaded_path.display().to_string(),
        ));
    }

    #[cfg(not(any(
        target_os = "android",
        target_os = "windows",
        target_os = "linux",
        target_os = "macos"
    )))]
    {
        Err("Instalasi otomatis tidak didukung pada platform ini.".to_string())
    }
}

pub async fn check_and_sync_update(ctx: &AppContext) -> Result<UpdateCheckResult, String> {
    let channel = ctx.update_channel.cloned();
    let repo = github_repo();
    let platform = current_platform_key();

    match check_for_update(&repo, APP_VERSION, channel, platform).await {
        Ok(UpdateCheckResult::UpdateAvailable(info)) => {
            save_cached_pending_update(&info);
            ctx.pending_update.clone().set(Some(info.clone()));
            Ok(UpdateCheckResult::UpdateAvailable(info))
        }
        Ok(UpdateCheckResult::UpToDate {
            current_version,
            channel,
        }) => {
            clear_cached_pending_update();
            ctx.pending_update.clone().set(None);
            Ok(UpdateCheckResult::UpToDate {
                current_version,
                channel,
            })
        }
        Err(err) => Err(err.user_message()),
    }
}
