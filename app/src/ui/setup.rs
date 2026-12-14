use dioxus::prelude::*;

use crate::config::{self, Config};
use crate::ui::icons::{situba_logo_src, Icon, UiIcon};

/// Shown when no Supabase anon key is compiled in or saved. The key is not secret, but it
/// is not committed; the admin pastes it once per machine.
#[component]
pub fn SetupScreen(config: Config) -> Element {
    let mut url = use_signal(|| config.url_or_default());
    let mut key = use_signal(String::new);
    let mut show_key = use_signal(|| false);
    let mut status = use_signal(|| None::<String>);

    let save = move |_| {
        match config::save_config(&url(), &key()) {
            Ok(path) => status.set(Some(format!(
                "Konfigurasi disimpan ke {}. Tutup lalu buka kembali aplikasi.",
                path.display()
            ))),
            Err(error) => status.set(Some(format!("Gagal menyimpan: {error}"))),
        }
    };

    let path = config::config_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "-".into());

    rsx! {
        div { class: "auth-wrap",
            div { class: "glass-card auth-card",
                div { class: "auth-brand",
                    img { class: "auth-logo-img", src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                    div {
                        h1 { class: "auth-title", "SITUBA" }
                        p { class: "auth-sub", "Siapkan koneksi Supabase" }
                    }
                }
                if let Some(message) = status() {
                    div { class: "alert alert-info",
                        UiIcon { icon: Icon::Info, size: 17 }
                        span { "{message}" }
                    }
                }
                div { class: "auth-form",
                    div { class: "field",
                        label { "URL project Supabase" }
                        input {
                            value: "{url}",
                            placeholder: "https://xxxx.supabase.co",
                            oninput: move |e| url.set(e.value()),
                        }
                    }
                    div { class: "field",
                        label { "Anon / publishable key" }
                        div { class: "input-icon-wrap",
                            input {
                                class: "input-has-trailing",
                                r#type: if show_key() { "text" } else { "password" },
                                value: "{key}",
                                placeholder: "sb_publishable_…",
                                oninput: move |e| key.set(e.value()),
                            }
                            button {
                                r#type: "button",
                                class: "input-trailing-btn",
                                "aria-label": if show_key() { "Sembunyikan key" } else { "Tampilkan key" },
                                onclick: move |_| show_key.set(!show_key()),
                                if show_key() {
                                    UiIcon { icon: Icon::EyeOff, size: 17 }
                                } else {
                                    UiIcon { icon: Icon::Eye, size: 17 }
                                }
                            }
                        }
                        span { class: "hint", "Hanya anon key. Jangan pernah menaruh service role key di aplikasi." }
                    }
                    button { class: "btn btn-primary", onclick: save,
                        UiIcon { icon: Icon::Save, size: 16 }
                        "Simpan konfigurasi"
                    }
                }
                p { class: "auth-foot",
                    "Berkas konfigurasi: {path}"
                    br {}
                    "Alternatif: set SITUBA_SUPABASE_URL dan SITUBA_SUPABASE_ANON_KEY."
                }
            }
        }
    }
}
