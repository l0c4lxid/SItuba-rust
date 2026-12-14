use dioxus::prelude::*;
use situba_core::auth;

use crate::state::{self, AppContext};
use crate::ui::icons::{situba_logo_src, Icon, UiIcon};

#[component]
pub fn Login(
    on_success: EventHandler<()>,
    on_register: EventHandler<()>,
    auth_notice: Option<String>,
) -> Element {
    let ctx = use_context::<AppContext>();
    let mut phone = use_signal(state::load_last_phone);
    let mut password = use_signal(String::new);
    let mut show_pass = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let submit = move |evt: FormEvent| {
        evt.prevent_default();
        if busy() {
            return;
        }
        let normalized = auth::normalize_phone(&phone());
        if normalized.is_empty() {
            error.set(Some("Nomor WhatsApp / HP wajib diisi.".into()));
            return;
        }
        let secret = password();
        if secret.is_empty() {
            error.set(Some("Password wajib diisi.".into()));
            return;
        }

        busy.set(true);
        error.set(None);

        let client = ctx.client.clone();
        let ctx_async = ctx.clone();
        spawn(async move {
            match client.sign_in(&normalized, &secret).await {
                Ok(session) => {
                    match client.profile(&session.access_token, session.user.id).await {
                        Ok(Some(profile)) if profile.is_active => {
                            state::save_last_phone(&phone());
                            state::save_session(&session);
                            state::save_cached_profile(&profile);
                            ctx_async.session.clone().set(Some(session));
                            ctx_async.set_profile(profile);
                            busy.set(false);
                            on_success.call(());
                        }
                        Ok(Some(_)) => {
                            let _ = client.sign_out(&session.access_token).await;
                            error.set(Some(
                                "Akun Anda belum aktif. Silakan hubungi admin.".into(),
                            ));
                            busy.set(false);
                        }
                        Ok(None) => {
                            let _ = client.sign_out(&session.access_token).await;
                            error.set(Some(
                                "Akun ini belum memiliki profil SITUBA. Hubungi administrator."
                                    .into(),
                            ));
                            busy.set(false);
                        }
                        Err(err) => {
                            error.set(Some(err.user_message()));
                            busy.set(false);
                        }
                    }
                }
                Err(err) => {
                    error.set(Some(err.user_message()));
                    busy.set(false);
                }
            }
        });
    };

    rsx! {
        div { class: "login-split",
            // Left Pane: Art matching Laravel auth/login.blade.php
            div { class: "login-art",
                div { class: "login-orb-top" }
                div { class: "login-orb-bottom" }

                div { class: "login-art-inner",
                    div { class: "login-brand-row",
                        img { class: "login-logo", src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                        span { class: "login-brand-name", "SITUBA" }
                    }

                    h1 { class: "login-headline",
                        "Deteksi TBC,"
                        br {}
                        span { "Lebih Cepat" }
                    }

                    p { class: "login-copy",
                        "Masuk ke dashboard untuk memantau kasus, validasi data, dan koordinasi penanganan TBC."
                    }

                    div { class: "login-trust",
                        span { class: "login-trust-item",
                            span { class: "login-trust-icon", UiIcon { icon: Icon::Server, size: 17 } }
                            "Terintegrasi"
                        }
                        span { class: "login-trust-item",
                            span { class: "login-trust-icon", UiIcon { icon: Icon::ShieldCheck, size: 17 } }
                            "Valid"
                        }
                    }
                }
            }

            // Right Pane: Form
            div { class: "login-form-pane",
                div { class: "login-form-box",
                    div { class: "login-mobile-brand",
                        img { class: "login-logo", style: "height:32px;", src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                        span { class: "login-brand-name", style: "font-size:20px;", "SITUBA" }
                    }

                    h2 { class: "login-welcome", "Selamat Datang" }
                    p { class: "login-sub", "Masuk ke akun Anda untuk melanjutkan." }

                    if let Some(note) = auth_notice {
                        div { class: "alert alert-ok",
                            UiIcon { icon: Icon::CheckDouble, size: 18 }
                            span { "{note}" }
                        }
                    }

                    if let Some(message) = error() {
                        div { class: "alert alert-error",
                            UiIcon { icon: Icon::Alert, size: 18 }
                            span { "{message}" }
                        }
                    }

                    form { class: "auth-form", onsubmit: submit,
                        div { class: "field",
                            label { r#for: "phone", "Nomor WhatsApp" }
                            div { class: "input-icon-wrap",
                                span { class: "input-leading-icon",
                                    UiIcon { icon: Icon::Phone, size: 16 }
                                }
                                input {
                                    id: "phone",
                                    class: "input-has-leading",
                                    r#type: "tel",
                                    inputmode: "tel",
                                    autocomplete: "username",
                                    placeholder: "08xxxxxxxxxx",
                                    value: "{phone}",
                                    oninput: move |e| phone.set(e.value()),
                                }
                            }
                        }

                        div { class: "field",
                            label { r#for: "password", "Password" }
                            div { class: "input-icon-wrap",
                                input {
                                    id: "password",
                                    class: "input-has-trailing",
                                    r#type: if show_pass() { "text" } else { "password" },
                                    autocomplete: "current-password",
                                    placeholder: "••••••••",
                                    value: "{password}",
                                    oninput: move |e| password.set(e.value()),
                                }
                                button {
                                    class: "input-trailing-btn",
                                    r#type: "button",
                                    "aria-label": if show_pass() { "Sembunyikan password" } else { "Tampilkan password" },
                                    onclick: move |_| show_pass.set(!show_pass()),
                                    if show_pass() {
                                        UiIcon { icon: Icon::EyeOff, size: 17 }
                                    } else {
                                        UiIcon { icon: Icon::Eye, size: 17 }
                                    }
                                }
                            }
                        }

                        button {
                            class: "btn btn-dark",
                            style: "width:100%;padding:13px 16px;margin-top:6px;font-size:14px;",
                            r#type: "submit",
                            disabled: busy(),
                            if busy() { "Memproses…" } else { "Masuk" }
                        }
                        p { class: "hint", style: "text-align:center;margin:8px 0 0;",
                            "Sesi login tersimpan otomatis di perangkat ini."
                        }
                    }

                    p { class: "login-foot",
                        "Belum punya akun? "
                        button {
                            class: "btn-link",
                            r#type: "button",
                            onclick: move |_| on_register.call(()),
                            "Daftar Sekarang"
                        }
                        br {}
                        "Akun baru memerlukan verifikasi admin sebelum dapat masuk."
                    }
                }
            }
        }
    }
}
