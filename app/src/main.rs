#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "android")]
mod android_bridge;
mod config;
mod state;
mod ui;

use dioxus::prelude::*;
use situba_core::SupabaseClient;

use crate::config::{load_config, Config};
use crate::state::AppContext;

fn main() {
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
    let session = use_signal(state::load_session);
    let profile = use_signal(|| None);
    let notice = use_signal(|| None::<String>);

    use_context_provider(|| AppContext {
        client,
        session,
        profile,
        notice,
    });

    rsx! { ui::Root {} }
}
