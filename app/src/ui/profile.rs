use dioxus::prelude::*;
use serde_json::json;
use situba_core::auth::display_phone;
use situba_core::BUCKET_AVATARS;
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{initials, pick_file, text_or_dash, Loading};
use crate::ui::icons::{Icon, UiIcon};

const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;

#[component]
pub fn ProfileView() -> Element {
    let ctx = use_context::<AppContext>();
    let Some(profile) = ctx.profile.cloned() else {
        return rsx! { Loading {} };
    };

    let mut name = use_signal(|| profile.name.clone());
    let mut address = use_signal(|| profile.address.clone().unwrap_or_default());
    let mut notes = use_signal(|| profile.notes.clone().unwrap_or_default());
    let mut error = use_signal(|| None::<String>);
    let mut saving = use_signal(|| false);
    let mut uploading_avatar = use_signal(|| false);

    let avatar_url = profile
        .avatar_path
        .as_deref()
        .filter(|p| !p.trim().is_empty())
        .map(|p| ctx.client.public_object_url(BUCKET_AVATARS, p));

    let avatar_ctx = ctx.clone();
    let avatar_id = profile.id;
    let old_avatar_path = profile.avatar_path.clone();
    let change_avatar = move |_| {
        if uploading_avatar() {
            return;
        }
        error.set(None);
        let file = match pick_file(
            "Pilih foto profil (PNG/JPG/WEBP)",
            "Gambar",
            &["png", "jpg", "jpeg", "webp"],
        ) {
            Ok(Some(f)) => f,
            Ok(None) => return,
            Err(err) => {
                error.set(Some(err));
                return;
            }
        };
        if file.bytes.len() > MAX_AVATAR_BYTES {
            error.set(Some("Ukuran foto profil maksimal 5 MB.".into()));
            return;
        }

        let ext = file
            .name
            .rsplit('.')
            .next()
            .map(|s| s.to_ascii_lowercase())
            .filter(|e| matches!(e.as_str(), "png" | "jpg" | "jpeg" | "webp"))
            .unwrap_or_else(|| "jpg".to_string());
        let new_path = format!("{avatar_id}/avatar-{}.{ext}", Uuid::new_v4());

        uploading_avatar.set(true);
        let client = avatar_ctx.client.clone();
        let token = avatar_ctx.token().unwrap_or_default();
        let prev = old_avatar_path.clone();
        let ctx = avatar_ctx.clone();
        spawn(async move {
            match client
                .upload_object(&token, BUCKET_AVATARS, &new_path, file.bytes, &file.mime, true)
                .await
            {
                Ok(stored_path) => {
                    let patch = json!({ "avatar_path": stored_path });
                    match client.update_profile(&token, avatar_id, &patch).await {
                        Ok(updated) => {
                            if let Some(old_path) = prev.filter(|p| !p.trim().is_empty() && p != &stored_path) {
                                let _ = client.delete_object(&token, BUCKET_AVATARS, &old_path).await;
                            }
                            ctx.set_profile(updated);
                            ctx.notify("Foto profil berhasil diperbarui.");
                        }
                        Err(err) => {
                            let _ = client.delete_object(&token, BUCKET_AVATARS, &stored_path).await;
                            error.set(Some(err.user_message()));
                        }
                    }
                }
                Err(err) => {
                    error.set(Some(err.user_message()));
                }
            }
            uploading_avatar.set(false);
        });
    };

    let save = move |evt: FormEvent| {
        evt.prevent_default();
        if saving() {
            return;
        }
        if name().trim().len() < 2 {
            error.set(Some("Nama wajib diisi.".into()));
            return;
        }
        saving.set(true);
        error.set(None);

        let client = ctx.client.clone();
        let token = ctx.token().unwrap_or_default();
        let id = profile.id;
        let patch = json!({
            "name": name().trim(),
            "address": optional(&address()),
            "notes": optional(&notes()),
        });
        let ctx = ctx.clone();
        spawn(async move {
            match client.update_profile(&token, id, &patch).await {
                Ok(updated) => {
                    ctx.set_profile(updated);
                    ctx.notify("Profil berhasil diperbarui.");
                    saving.set(false);
                }
                Err(error_value) => {
                    error.set(Some(error_value.user_message()));
                    saving.set(false);
                }
            }
        });
    };

    rsx! {
        // Green info banner matching profile/edit.blade.php
        div { class: "alert alert-info", style: "margin-bottom:20px;",
            span { style: "color:#059669;margin-top:2px;", UiIcon { icon: Icon::Info, size: 19 } }
            div {
                div { style: "font-weight:700;color:#166534;font-size:13.5px;margin-bottom:2px;", "Silakan perbarui profil Anda." }
                div { style: "font-size:13px;color:#15803d;", "Lengkapi data agar koordinasi skrining dan tindak lanjut berjalan lebih cepat." }
            }
        }

        // Why profile matters card
        div { class: "glass-card", style: "margin-bottom:20px;",
            div { class: "card-head",
                div {
                    h3 { class: "card-title", "Kenapa profil penting?" }
                    p { class: "card-sub", "Data profil yang lengkap membantu tim lintas peran mengenali penanggung jawab dan mempercepat tindak lanjut kasus." }
                }
            }
            div { class: "grid-3",
                div { class: "benefit-item",
                    div { class: "benefit-icon pill-emerald", UiIcon { icon: Icon::ShieldCheck, size: 18 } }
                    div {
                        p { class: "cell-main", style: "margin:0 0 2px;font-size:13.5px;", "Identitas jelas" }
                        p { class: "cell-sub", style: "margin:0;", "Memudahkan verifikasi dan pelaporan." }
                    }
                }
                div { class: "benefit-item",
                    div { class: "benefit-icon pill-blue", UiIcon { icon: Icon::MapPin, size: 18 } }
                    div {
                        p { class: "cell-main", style: "margin:0 0 2px;font-size:13.5px;", "Alamat akurat" }
                        p { class: "cell-sub", style: "margin:0;", "Koordinasi lapangan lebih cepat." }
                    }
                }
                div { class: "benefit-item",
                    div { class: "benefit-icon pill-red", UiIcon { icon: Icon::Lock, size: 18 } }
                    div {
                        p { class: "cell-main", style: "margin:0 0 2px;font-size:13.5px;", "Keamanan data" }
                        p { class: "cell-sub", style: "margin:0;", "Akun terlindungi dan dapat ditelusuri." }
                    }
                }
            }
        }

        form { onsubmit: save,
            if let Some(message) = error() {
                div { class: "alert alert-error",
                    UiIcon { icon: Icon::Alert, size: 18 }
                    span { "{message}" }
                }
            }

            div { class: "form-grid",
                // Left 7 cols: Detail Profil
                div { class: "span-7",
                    div { class: "glass-card", style: "height:100%;",
                        div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                            div { class: "stat-icon-box", UiIcon { icon: Icon::UserSettings, size: 22 } }
                            div {
                                h3 { class: "card-title", "Detail Profil" }
                                p { class: "card-sub", "Perbarui identitas dan informasi tambahan Anda." }
                            }
                        }

                        div { class: "profile-avatar-row",
                            if let Some(url) = avatar_url {
                                img { class: "avatar-lg", src: "{url}", alt: "{profile.name}" }
                            } else {
                                div { class: "avatar-lg", "{initials(&profile.name)}" }
                            }
                            div {
                                button {
                                    class: "btn btn-sm",
                                    r#type: "button",
                                    disabled: uploading_avatar(),
                                    onclick: change_avatar,
                                    UiIcon { icon: Icon::Upload, size: 14 }
                                    span { if uploading_avatar() { "Mengunggah foto…" } else { "Ubah Foto Profil" } }
                                }
                                div { class: "hint", style: "margin-top:4px;", "PNG/JPG/WEBP, maksimal 5 MB (Supabase Storage)" }
                            }
                        }

                        div { class: "form-grid",
                            div { class: "field span-6",
                                label { "Nama Lengkap" }
                                input {
                                    value: "{name}",
                                    oninput: move |e| name.set(e.value()),
                                }
                            }
                            div { class: "field span-6",
                                label { "Instansi / Organisasi" }
                                input {
                                    readonly: true,
                                    value: "{text_or_dash(profile.organization.as_deref())}",
                                }
                            }
                            div { class: "field span-6",
                                label { "NIK" }
                                input {
                                    readonly: true,
                                    value: "{text_or_dash(profile.nik.as_deref())}",
                                }
                            }
                            div { class: "field span-6",
                                label { "Alamat Lengkap" }
                                input {
                                    placeholder: "Alamat tempat tinggal",
                                    value: "{address}",
                                    oninput: move |e| address.set(e.value()),
                                }
                            }
                            div { class: "field span-12",
                                label { "Catatan" }
                                textarea {
                                    placeholder: "Catatan tambahan (opsional)",
                                    value: "{notes}",
                                    oninput: move |e| notes.set(e.value()),
                                }
                            }
                        }
                    }
                }

                // Right 5 cols: Akun & Wilayah
                div { class: "span-5",
                    div { class: "glass-card", style: "height:100%;",
                        div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                            div { class: "stat-icon-box", style: "background:#1f2937;box-shadow:0 8px 16px rgba(31,41,55,0.2);",
                                UiIcon { icon: Icon::Lock, size: 21 }
                            }
                            div {
                                h3 { class: "card-title", "Informasi & Keamanan Akun" }
                                p { class: "card-sub", "Identitas login dan wilayah kerja terdaftar." }
                            }
                        }

                        div { class: "auth-form",
                            div { class: "field",
                                label { "Nomor HP Login" }
                                input {
                                    readonly: true,
                                    value: "{display_phone(&profile.phone)}",
                                }
                            }
                            div { class: "field",
                                label { "Peran" }
                                input {
                                    readonly: true,
                                    value: "{profile.role.label()}",
                                }
                            }
                            div { class: "field",
                                label { "Wilayah" }
                                input {
                                    readonly: true,
                                    value: profile.area().unwrap_or_else(|| "-".to_string()),
                                }
                            }
                            div { class: "field",
                                label { "Status Akun" }
                                div {
                                    if profile.is_active {
                                        span { class: "badge badge-ok", "Aktif" }
                                    } else {
                                        span { class: "badge badge-danger", "Nonaktif" }
                                    }
                                }
                            }
                            div { class: "alert alert-warn", style: "margin:4px 0 0;font-style:italic;font-size:12px;",
                                UiIcon { icon: Icon::Info, size: 15 }
                                span { "Nomor HP, peran, NIK, dan wilayah kerja hanya dapat diubah oleh administrator." }
                            }
                        }
                    }
                }
            }

            div { class: "toolbar", style: "justify-content:flex-end;margin-top:20px;",
                button {
                    class: "glass-button-cta",
                    r#type: "submit",
                    disabled: saving(),
                    UiIcon { icon: Icon::Save, size: 16 }
                    span { if saving() { "Menyimpan…" } else { "Simpan Perubahan" } }
                }
            }
        }
    }
}

fn optional(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}
