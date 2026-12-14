use dioxus::prelude::*;
use serde_json::json;
use situba_core::auth::display_phone;
use situba_core::BUCKET_AVATARS;
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{initials, pick_file, Loading};
use crate::ui::icons::{Icon, UiIcon};

const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;

#[component]
pub fn ProfileView() -> Element {
    let ctx = use_context::<AppContext>();
    let Some(profile) = ctx.profile.cloned() else {
        return rsx! { Loading {} };
    };

    let mut name = use_signal(|| profile.name.clone());
    let mut organization = use_signal(|| profile.organization.clone().unwrap_or_default());
    let mut nik = use_signal(|| profile.nik.clone().unwrap_or_default());
    let mut address = use_signal(|| profile.address.clone().unwrap_or_default());
    let mut notes = use_signal(|| profile.notes.clone().unwrap_or_default());
    let mut error = use_signal(|| None::<String>);
    let mut saving = use_signal(|| false);
    let mut uploading_avatar = use_signal(|| false);

    let mut new_password = use_signal(String::new);
    let mut confirm_password = use_signal(String::new);
    let mut show_pw = use_signal(|| false);
    let mut show_pw_confirm = use_signal(|| false);
    let mut pw_busy = use_signal(|| false);
    let mut pw_error = use_signal(|| None::<String>);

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
        uploading_avatar.set(true);
        let client = avatar_ctx.client.clone();
        let token = avatar_ctx.token().unwrap_or_default();
        let prev = old_avatar_path.clone();
        let ctx_done = avatar_ctx.clone();
        spawn(async move {
            let file = match pick_file(
                "Pilih foto profil (PNG/JPG/WEBP)",
                "Gambar",
                &["png", "jpg", "jpeg", "webp"],
            )
            .await
            {
                Ok(Some(f)) => f,
                Ok(None) => {
                    uploading_avatar.set(false);
                    return;
                }
                Err(err) => {
                    error.set(Some(err));
                    uploading_avatar.set(false);
                    return;
                }
            };
            if file.bytes.len() > MAX_AVATAR_BYTES {
                error.set(Some("Ukuran foto profil maksimal 5 MB.".into()));
                uploading_avatar.set(false);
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
                            ctx_done.set_profile(updated);
                            ctx_done.notify("Foto profil berhasil diperbarui.");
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

    let ctx_save_outer = ctx.clone();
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

        let client = ctx_save_outer.client.clone();
        let token = ctx_save_outer.token().unwrap_or_default();
        let id = profile.id;
        let patch = json!({
            "name": name().trim(),
            "organization": optional(&organization()),
            "nik": optional(&nik()),
            "address": optional(&address()),
            "notes": optional(&notes()),
        });
        let ctx_save = ctx_save_outer.clone();
        spawn(async move {
            match client.update_profile(&token, id, &patch).await {
                Ok(updated) => {
                    ctx_save.set_profile(updated);
                    ctx_save.notify("Profil berhasil diperbarui.");
                    saving.set(false);
                }
                Err(error_value) => {
                    error.set(Some(error_value.user_message()));
                    saving.set(false);
                }
            }
        });
    };

    let ctx_pw = ctx.clone();
    let change_password = move |evt: FormEvent| {
        evt.prevent_default();
        if pw_busy() {
            return;
        }
        let pw = new_password();
        let cpw = confirm_password();
        if pw.chars().count() < 6 {
            pw_error.set(Some("Password baru minimal 6 karakter.".into()));
            return;
        }
        if pw != cpw {
            pw_error.set(Some("Konfirmasi password tidak cocok.".into()));
            return;
        }
        pw_busy.set(true);
        pw_error.set(None);

        let client = ctx_pw.client.clone();
        let token = ctx_pw.token().unwrap_or_default();
        let ctx_done = ctx_pw.clone();
        spawn(async move {
            match client.update_password(&token, &pw).await {
                Ok(()) => {
                    new_password.set(String::new());
                    confirm_password.set(String::new());
                    ctx_done.notify("Password akun berhasil diperbarui.");
                    pw_busy.set(false);
                }
                Err(e) => {
                    pw_error.set(Some(e.user_message()));
                    pw_busy.set(false);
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

        div { class: "form-grid",
            // Left 7 cols: Detail Profil
            form { class: "span-7", onsubmit: save,
                div { class: "glass-card", style: "height:100%;display:flex;flex-direction:column;",
                    div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                        div { class: "stat-icon-box", UiIcon { icon: Icon::UserSettings, size: 22 } }
                        div {
                            h3 { class: "card-title", "Detail Profil" }
                            p { class: "card-sub", "Perbarui identitas dan informasi tambahan Anda." }
                        }
                    }

                    if let Some(message) = error() {
                        div { class: "alert alert-error",
                            UiIcon { icon: Icon::Alert, size: 18 }
                            span { "{message}" }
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
                                    required: true,
                                    value: "{name}",
                                    oninput: move |e| name.set(e.value()),
                                }
                            }
                            div { class: "field span-6",
                                label { "Instansi / Organisasi" }
                                input {
                                    placeholder: "Nama puskesmas / kelurahan / posyandu",
                                    value: "{organization}",
                                    oninput: move |e| organization.set(e.value()),
                                }
                            }
                            div { class: "field span-6",
                                label { "NIK" }
                                input {
                                    placeholder: "16 digit NIK (opsional)",
                                    value: "{nik}",
                                    oninput: move |e| nik.set(e.value()),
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

                        div { class: "toolbar", style: "justify-content:flex-end;margin-top:auto;padding-top:16px;",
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

                // Right 5 cols: Akun, Wilayah & Ganti Password
                div { class: "span-5",
                    div { class: "glass-card", style: "height:100%;",
                        div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                            div { class: "stat-icon-box", style: "background:#1f2937;box-shadow:0 8px 16px rgba(31,41,55,0.2);",
                                UiIcon { icon: Icon::Lock, size: 21 }
                            }
                            div {
                                h3 { class: "card-title", "Informasi & Keamanan Akun" }
                                p { class: "card-sub", "Identitas login, wilayah kerja, dan ganti password." }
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
                                span { "Nomor HP, peran, dan wilayah kerja hanya dapat diubah oleh administrator Pemda." }
                            }
                        }

                        hr { class: "sep", style: "margin:18px 0;" }

                        form { class: "auth-form", onsubmit: change_password,
                            h4 { style: "margin:0;font-size:14px;font-weight:700;color:var(--glass-heading);",
                                "Ganti Password"
                            }
                            if let Some(msg) = pw_error() {
                                div { class: "alert alert-error", style: "margin:0;",
                                    UiIcon { icon: Icon::Alert, size: 16 }
                                    span { "{msg}" }
                                }
                            }
                            div { class: "field",
                                label { r#for: "new-pw", "Password Baru" }
                                div { class: "pw-wrap",
                                    input {
                                        id: "new-pw",
                                        r#type: if show_pw() { "text" } else { "password" },
                                        placeholder: "Minimal 6 karakter",
                                        value: "{new_password}",
                                        oninput: move |e| new_password.set(e.value()),
                                    }
                                    button {
                                        r#type: "button",
                                        class: "pw-toggle",
                                        onclick: move |_| show_pw.set(!show_pw()),
                                        if show_pw() { "Tutup" } else { "Lihat" }
                                    }
                                }
                            }
                            div { class: "field",
                                label { r#for: "confirm-pw", "Konfirmasi Password Baru" }
                                div { class: "pw-wrap",
                                    input {
                                        id: "confirm-pw",
                                        r#type: if show_pw_confirm() { "text" } else { "password" },
                                        placeholder: "Ulangi password baru",
                                        value: "{confirm_password}",
                                        oninput: move |e| confirm_password.set(e.value()),
                                    }
                                    button {
                                        r#type: "button",
                                        class: "pw-toggle",
                                        onclick: move |_| show_pw_confirm.set(!show_pw_confirm()),
                                        if show_pw_confirm() { "Tutup" } else { "Lihat" }
                                    }
                                }
                            }
                            button {
                                class: "btn btn-secondary",
                                r#type: "submit",
                                disabled: pw_busy(),
                                UiIcon { icon: Icon::Lock, size: 15 }
                                span { if pw_busy() { "Memperbarui…" } else { "Perbarui Password" } }
                            }
                        }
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
