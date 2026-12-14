#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "android")]
mod android_bridge;
mod config;
mod state;
mod ui;
mod updater;

use dioxus::prelude::*;
use situba_core::SupabaseClient;

use crate::config::{load_config, Config};
use crate::state::AppContext;

fn main() {
    updater::cleanup_stale_update_files();

    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config as DesktopConfig, LogicalSize, WindowBuilder};
        dioxus::LaunchBuilder::desktop()
            .with_cfg(
                DesktopConfig::new().with_window(
                    WindowBuilder::new()
                        .with_title("SITUBA")
                        .with_inner_size(LogicalSize::new(1280.0, 860.0)),
                ),
            )
            .launch(App);
    }
    #[cfg(not(feature = "desktop"))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let config = use_hook(load_config);
    if !config.is_ready() {
        return rsx! {
            style { dangerous_inner_html: ui::CSS }
            ui::SetupScreen { config }
        };
    }
    rsx! {
        style { dangerous_inner_html: ui::CSS }
        AppInner { config }
    }
}

#[component]
fn AppInner(config: Config) -> Element {
    let client = use_hook(|| SupabaseClient::new(config.url.clone(), config.anon_key.clone()));
    let initial_session = use_hook(state::load_session);
    let initial_profile = use_hook(|| {
        initial_session.as_ref().and_then(|s| {
            state::load_cached_profile().filter(|p| p.id == s.user.id && p.is_active)
        })
    });
    let session = use_signal(move || initial_session);
    let profile = use_signal(move || initial_profile);
    let notice = use_signal(|| None::<String>);
    let initial_channel = use_hook(updater::load_update_channel);
    let initial_pending_update = use_hook(updater::load_cached_pending_update);
    let update_channel = use_signal(move || initial_channel);
    let pending_update = use_signal(move || initial_pending_update);

    let app_ctx = use_context_provider(|| AppContext {
        client,
        session,
        profile,
        notice,
        update_channel,
        pending_update,
    });

    let keep_ctx = app_ctx.clone();
    use_future(move || {
        let ctx = keep_ctx.clone();
        async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(300)).await;
                state::refresh_session_if_needed(&ctx).await;
            }
        }
    });

    let upd_ctx = app_ctx.clone();
    use_future(move || {
        let ctx = upd_ctx.clone();
        async move {
            let _ = updater::check_and_sync_update(&ctx).await;
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(1800)).await;
                let _ = updater::check_and_sync_update(&ctx).await;
            }
        }
    });

    rsx! { ui::Root {} }
}
