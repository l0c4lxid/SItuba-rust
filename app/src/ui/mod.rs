pub mod components;
mod css;
mod dashboard;
pub mod icons;
mod info;
mod login;
mod management;
mod materials;
mod profile;
mod screenings;
mod setup;
mod shell;

pub use css::CSS;
pub use setup::SetupScreen;

use dioxus::prelude::*;

use crate::state::{boot_session, AppContext, Boot};
use crate::ui::icons::situba_logo_src;

#[component]
pub fn Root() -> Element {
    let ctx = use_context::<AppContext>();
    let boot_ctx = ctx.clone();
    let mut boot = use_resource(move || {
        let ctx = boot_ctx.clone();
        async move { boot_session(&ctx).await }
    });

    if ctx.session.cloned().is_none() {
        return rsx! {
            login::Login { on_success: move |_| boot.restart() }
        };
    }

    match boot.cloned() {
        None | Some(Boot::LoggedOut) => rsx! { FullPageLoading {} },
        Some(Boot::Ready) => rsx! { shell::Shell {} },
        Some(Boot::Error(message)) => rsx! {
            BootError {
                message,
                on_retry: move |_| boot.restart(),
                on_logout: move |_| ctx.sign_out_local(),
            }
        },
    }
}

#[component]
fn FullPageLoading() -> Element {
    rsx! {
        div { class: "auth-wrap",
            div { class: "glass-card auth-card",
                div { class: "auth-brand",
                    img { class: "auth-logo-img", src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                    div {
                        h1 { class: "auth-title", "SITUBA" }
                        p { class: "auth-sub", "Memuat sesi…" }
                    }
                }
                div { class: "empty",
                    div { class: "spinner" }
                    p { "Menghubungkan ke server…" }
                }
            }
        }
    }
}

#[component]
fn BootError(
    message: String,
    on_retry: EventHandler<()>,
    on_logout: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "auth-wrap",
            div { class: "glass-card auth-card",
                div { class: "auth-brand",
                    img { class: "auth-logo-img", src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                    div {
                        h1 { class: "auth-title", "Tidak dapat memuat akun" }
                        p { class: "auth-sub", "Sesi tersimpan tetapi profil gagal dimuat." }
                    }
                }
                div { class: "alert alert-error", "{message}" }
                div { class: "toolbar",
                    button { class: "btn btn-primary", onclick: move |_| on_retry.call(()), "Coba lagi" }
                    button { class: "btn", onclick: move |_| on_logout.call(()), "Keluar" }
                }
            }
        }
    }
}
