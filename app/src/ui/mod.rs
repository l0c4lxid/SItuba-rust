pub mod components;
mod css;
mod dashboard;
pub mod icons;
mod info;
mod login;
mod management;
mod materials;
mod news;
mod partnerships;
mod profile;
mod register;
mod screenings;
mod setup;
mod shell;
pub mod swal;
mod update_modal;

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

    let mut show_register = use_signal(|| false);
    let mut auth_notice = use_signal(|| None::<String>);
    let pending_update = ctx.pending_update.cloned();

    let content = if ctx.session.cloned().is_none() {
        if show_register() {
            rsx! {
                register::Register {
                    on_back: move |_| show_register.set(false),
                    on_registered: move |msg| {
                        auth_notice.set(Some(msg));
                        show_register.set(false);
                    },
                }
            }
        } else {
            rsx! {
                login::Login {
                    auth_notice: auth_notice(),
                    on_register: move |_| {
                        auth_notice.set(None);
                        show_register.set(true);
                    },
                    on_success: move |_| {
                        auth_notice.set(None);
                        boot.restart();
                    },
                }
            }
        }
    } else {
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
    };

    rsx! {
        {content}
        if let Some(update_info) = pending_update {
            update_modal::MandatoryUpdateModal { info: update_info }
        }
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
