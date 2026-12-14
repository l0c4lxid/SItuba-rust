//! Shared app state, resilient session persistence, and token keep-alive.

use chrono::Utc;
use dioxus::prelude::*;
use situba_core::{Error as CoreError, Profile, Session, SupabaseClient, UpdateChannel, UpdateInfo};
use std::path::PathBuf;

use crate::config;

#[cfg(target_os = "android")]
const PREFS_SESSION_KEY: &str = "session_json";
#[cfg(target_os = "android")]
const PREFS_PROFILE_KEY: &str = "profile_json";
#[cfg(target_os = "android")]
const PREFS_LAST_PHONE_KEY: &str = "last_phone";

#[derive(Clone)]
pub struct AppContext {
    pub client: SupabaseClient,
    pub session: Signal<Option<Session>>,
    pub profile: Signal<Option<Profile>>,
    pub notice: Signal<Option<String>>,
    pub update_channel: Signal<UpdateChannel>,
    pub pending_update: Signal<Option<UpdateInfo>>,
}

impl AppContext {
    pub fn token(&self) -> Option<String> {
        self.session
            .read()
            .as_ref()
            .map(|s| s.access_token.clone())
    }

    pub fn set_profile(&self, profile: Profile) {
        self.profile.clone().set(Some(profile));
    }

    /// Clear local credentials after explicit logout, revoked refresh token, or inactive account.
    pub fn sign_out_local(&self) {
        clear_session();
        self.session.clone().set(None);
        self.profile.clone().set(None);
    }

    pub fn notify(&self, message: impl Into<String>) {
        self.notice.clone().set(Some(message.into()));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Boot {
    LoggedOut,
    Ready,
    Error(String),
}

fn finish_with_profile(ctx: &AppContext, profile: Profile) -> Boot {
    if profile.is_active {
        save_cached_profile(&profile);
        ctx.set_profile(profile);
        Boot::Ready
    } else {
        ctx.sign_out_local();
        Boot::Error("Akun Anda belum aktif. Hubungi admin.".into())
    }
}

fn offline_fallback_or_error(ctx: &AppContext, session: &Session, err: CoreError) -> Boot {
    if let Some(cached) = load_cached_profile() {
        if cached.id == session.user.id && cached.is_active {
            ctx.set_profile(cached);
            ctx.notify("Mode offline sementara — menyambungkan ulang sesi…");
            return Boot::Ready;
        }
    }
    Boot::Error(err.user_message())
}

/// Runs once per launch (and again after login): refresh an expired token, load the
/// profile, and keep saved credentials intact across transient network outages.
pub async fn boot_session(ctx: &AppContext) -> Boot {
    let Some(mut session) = ctx.session.cloned() else {
        return Boot::LoggedOut;
    };

    if session.is_expired() {
        match ctx.client.refresh(&session.refresh_token).await {
            Ok(next) => {
                save_session(&next);
                ctx.session.clone().set(Some(next.clone()));
                session = next;
            }
            Err(CoreError::Api(_)) => {
                ctx.sign_out_local();
                return Boot::LoggedOut;
            }
            Err(err) => {
                return offline_fallback_or_error(ctx, &session, err);
            }
        }
    }

    match ctx.client.profile(&session.access_token, session.user.id).await {
        Ok(Some(profile)) => finish_with_profile(ctx, profile),
        Ok(None) => Boot::Error(
            "Akun ini belum memiliki profil SITUBA. Hubungi administrator.".into(),
        ),
        Err(CoreError::Api(_)) => {
            // Access token might have expired slightly early or clocked skewed; try one refresh.
            match ctx.client.refresh(&session.refresh_token).await {
                Ok(next) => {
                    save_session(&next);
                    ctx.session.clone().set(Some(next.clone()));
                    session = next;
                    match ctx.client.profile(&session.access_token, session.user.id).await {
                        Ok(Some(profile)) => finish_with_profile(ctx, profile),
                        Ok(None) => Boot::Error(
                            "Akun ini belum memiliki profil SITUBA. Hubungi administrator.".into(),
                        ),
                        Err(err) => offline_fallback_or_error(ctx, &session, err),
                    }
                }
                Err(CoreError::Api(_)) => {
                    ctx.sign_out_local();
                    Boot::LoggedOut
                }
                Err(err) => offline_fallback_or_error(ctx, &session, err),
            }
        }
        Err(err) => offline_fallback_or_error(ctx, &session, err),
    }
}

/// Refreshes the Supabase access token proactively in the background when within
/// 10 minutes of expiry. Ignores transient network failures so users stay logged in.
pub async fn refresh_session_if_needed(ctx: &AppContext) {
    let Some(session) = ctx.session.cloned() else {
        return;
    };

    let needs_refresh = match session.expires_at {
        Some(at) => Utc::now().timestamp() + 600 >= at,
        None => false,
    };
    if !needs_refresh {
        return;
    }

    match ctx.client.refresh(&session.refresh_token).await {
        Ok(next) => {
            save_session(&next);
            ctx.session.clone().set(Some(next));
        }
        Err(CoreError::Api(_)) => {
            ctx.sign_out_local();
        }
        Err(_) => {}
    }
}

fn state_file_path(filename: &str) -> Option<PathBuf> {
    config::session_path().and_then(|p| p.parent().map(|dir| dir.join(filename)))
}

fn write_state_file(path: Option<PathBuf>, content: &str) {
    let Some(path) = path else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, content);
}

pub fn load_session() -> Option<Session> {
    #[cfg(target_os = "android")]
    {
        if let Some(text) = crate::android_bridge::prefs_get(PREFS_SESSION_KEY) {
            if let Ok(sess) = serde_json::from_str::<Session>(&text) {
                return Some(sess);
            }
        }
        if let Some(path) = config::session_path() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(sess) = serde_json::from_str::<Session>(&text) {
                    let _ = crate::android_bridge::prefs_set(PREFS_SESSION_KEY, &text);
                    return Some(sess);
                }
            }
        }
        None
    }
    #[cfg(not(target_os = "android"))]
    {
        let path = config::session_path()?;
        let text = std::fs::read_to_string(path).ok()?;
        serde_json::from_str::<Session>(&text).ok()
    }
}

pub fn save_session(session: &Session) {
    if let Ok(body) = serde_json::to_string(session) {
        #[cfg(target_os = "android")]
        {
            let _ = crate::android_bridge::prefs_set(PREFS_SESSION_KEY, &body);
        }
        write_state_file(config::session_path(), &body);
    }
}

pub fn clear_session() {
    #[cfg(target_os = "android")]
    {
        crate::android_bridge::prefs_remove(PREFS_SESSION_KEY);
    }
    if let Some(path) = config::session_path() {
        let _ = std::fs::remove_file(path);
    }
    clear_cached_profile();
}

pub fn load_cached_profile() -> Option<Profile> {
    #[cfg(target_os = "android")]
    {
        if let Some(text) = crate::android_bridge::prefs_get(PREFS_PROFILE_KEY) {
            if let Ok(p) = serde_json::from_str::<Profile>(&text) {
                return Some(p);
            }
        }
    }
    let path = state_file_path("profile.json")?;
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<Profile>(&text).ok()
}

pub fn save_cached_profile(profile: &Profile) {
    if let Ok(body) = serde_json::to_string(profile) {
        #[cfg(target_os = "android")]
        {
            let _ = crate::android_bridge::prefs_set(PREFS_PROFILE_KEY, &body);
        }
        write_state_file(state_file_path("profile.json"), &body);
    }
}

pub fn clear_cached_profile() {
    #[cfg(target_os = "android")]
    {
        crate::android_bridge::prefs_remove(PREFS_PROFILE_KEY);
    }
    if let Some(path) = state_file_path("profile.json") {
        let _ = std::fs::remove_file(path);
    }
}

pub fn load_last_phone() -> String {
    #[cfg(target_os = "android")]
    {
        if let Some(phone) = crate::android_bridge::prefs_get(PREFS_LAST_PHONE_KEY) {
            if !phone.trim().is_empty() {
                return phone;
            }
        }
    }
    state_file_path("last_phone.txt")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

pub fn save_last_phone(phone: &str) {
    let clean = phone.trim();
    if clean.is_empty() {
        return;
    }
    #[cfg(target_os = "android")]
    {
        let _ = crate::android_bridge::prefs_set(PREFS_LAST_PHONE_KEY, clean);
    }
    write_state_file(state_file_path("last_phone.txt"), clean);
}
