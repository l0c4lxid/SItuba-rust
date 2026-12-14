//! Shared app state and the launch-time session bootstrap.

use dioxus::prelude::*;
use situba_core::{Profile, Session, SupabaseClient};

use crate::config;

#[derive(Clone)]
pub struct AppContext {
    pub client: SupabaseClient,
    pub session: Signal<Option<Session>>,
    pub profile: Signal<Option<Profile>>,
    pub notice: Signal<Option<String>>,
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

    /// Clear local credentials after logout or an inactive account.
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

/// Runs once per launch (and again after login): refresh an expired token, load the
/// profile, and refuse inactive accounts.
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
            Err(_) => {
                ctx.sign_out_local();
                return Boot::LoggedOut;
            }
        }
    }

    match ctx.client.profile(&session.access_token, session.user.id).await {
        Ok(Some(profile)) if profile.is_active => {
            ctx.set_profile(profile);
            Boot::Ready
        }
        Ok(Some(_)) => {
            ctx.sign_out_local();
            Boot::Error("Akun Anda belum aktif. Hubungi admin.".into())
        }
        Ok(None) => Boot::Error(
            "Akun ini belum memiliki profil SITUBA. Hubungi administrator.".into(),
        ),
        Err(error) => Boot::Error(error.user_message()),
    }
}

pub fn load_session() -> Option<Session> {
    let path = config::session_path()?;
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<Session>(&text).ok()
}

pub fn save_session(session: &Session) {
    let Some(path) = config::session_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(body) = serde_json::to_string_pretty(session) {
        let _ = std::fs::write(path, body);
    }
}

pub fn clear_session() {
    if let Some(path) = config::session_path() {
        let _ = std::fs::remove_file(path);
    }
}
