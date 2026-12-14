use dioxus::prelude::*;
use situba_core::{auth, RegisterInput, RegistrationOption, Role};
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::icons::{situba_logo_src, Icon, UiIcon};

#[component]
pub fn Register(
    on_back: EventHandler<()>,
    on_registered: EventHandler<String>,
) -> Element {
    let ctx = use_context::<AppContext>();

    let mut role = use_signal(|| Role::Kader);
    let mut name = use_signal(String::new);
    let mut phone = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut password_confirm = use_signal(String::new);
    let mut show_pass = use_signal(|| false);
    let mut show_confirm = use_signal(|| false);

    // Role-specific fields
    let mut org_name = use_signal(String::new);
    let mut address = use_signal(String::new);
    let mut selected_kelurahan_id = use_signal(String::new);
    let mut selected_puskesmas_id = use_signal(String::new);
    let mut kelurahan_search = use_signal(String::new);
    let mut puskesmas_search = use_signal(String::new);
    let mut rw_code = use_signal(String::new);
    let mut rt_code = use_signal(String::new);

    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let options_client = ctx.client.clone();
    let options_res = use_resource(move || {
        let client = options_client.clone();
        async move {
            client
                .registration_options()
                .await
                .map_err(|e| e.user_message())
        }
    });

    let all_options: Vec<RegistrationOption> = options_res
        .cloned()
        .and_then(|r| r.ok())
        .unwrap_or_default();

    let kel_q = kelurahan_search().trim().to_lowercase();
    let kelurahan_options: Vec<RegistrationOption> = all_options
        .iter()
        .filter(|o| o.role == Role::Kelurahan)
        .filter(|o| {
            kel_q.is_empty()
                || o.name.to_lowercase().contains(&kel_q)
                || o.organization
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&kel_q)
        })
        .cloned()
        .collect();

    let pusk_q = puskesmas_search().trim().to_lowercase();
    let puskesmas_options: Vec<RegistrationOption> = all_options
        .iter()
        .filter(|o| o.role == Role::Puskesmas)
        .filter(|o| {
            pusk_q.is_empty()
                || o.name.to_lowercase().contains(&pusk_q)
                || o.organization
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&pusk_q)
        })
        .cloned()
        .collect();

    let all_options_for_submit = all_options.clone();
    let submit = move |evt: FormEvent| {
        evt.prevent_default();
        if busy() {
            return;
        }
        error.set(None);

        let clean_name = name().trim().to_string();
        if clean_name.len() < 2 {
            error.set(Some("Nama lengkap wajib diisi (minimal 2 karakter).".into()));
            return;
        }

        let normalized_phone = auth::normalize_phone(&phone());
        if normalized_phone.len() < 9 {
            error.set(Some("Nomor WhatsApp / HP tidak valid.".into()));
            return;
        }

        let secret = password();
        if secret.len() < 6 {
            error.set(Some("Password minimal 6 karakter.".into()));
            return;
        }
        if secret != password_confirm() {
            error.set(Some("Konfirmasi password tidak cocok.".into()));
            return;
        }

        let selected_role = role();
        let (organization, addr, sup_id, kel_id, rw, rt) = match selected_role {
            Role::Kader => {
                let kel_uuid = Uuid::parse_str(selected_kelurahan_id().trim()).ok();
                let Some(kel_id) = kel_uuid else {
                    error.set(Some("Pilih kelurahan tempat Anda bertugas.".into()));
                    return;
                };
                let rw_val = digits_only(&rw_code());
                let rt_val = digits_only(&rt_code());
                if rw_val.is_empty() || rw_val.len() > 3 || rt_val.is_empty() || rt_val.len() > 3 {
                    error.set(Some("RW dan RT wajib berupa angka (1–3 digit).".into()));
                    return;
                }
                let sup = all_options_for_submit
                    .iter()
                    .find(|o| o.id == kel_id)
                    .and_then(|o| o.supervisor_id);
                let org = all_options_for_submit
                    .iter()
                    .find(|o| Some(o.id) == sup)
                    .map(|o| o.organization.clone().unwrap_or_else(|| o.name.clone()));
                (org, None, sup, Some(kel_id), Some(pad3(&rw_val)), Some(pad3(&rt_val)))
            }
            Role::Kelurahan => {
                let clean_org = org_name().trim().to_string();
                let clean_addr = address().trim().to_string();
                if clean_org.len() < 2 {
                    error.set(Some("Nama kelurahan wajib diisi.".into()));
                    return;
                }
                if clean_addr.len() < 4 {
                    error.set(Some("Alamat kelurahan wajib diisi.".into()));
                    return;
                }
                let pusk_uuid = Uuid::parse_str(selected_puskesmas_id().trim()).ok();
                let Some(sup) = pusk_uuid else {
                    error.set(Some("Pilih Puskesmas Pembina.".into()));
                    return;
                };
                (Some(clean_org), Some(clean_addr), Some(sup), None, None, None)
            }
            Role::Puskesmas => {
                let clean_org = org_name().trim().to_string();
                let clean_addr = address().trim().to_string();
                if clean_org.len() < 2 {
                    error.set(Some("Nama puskesmas wajib diisi.".into()));
                    return;
                }
                if clean_addr.len() < 4 {
                    error.set(Some("Alamat puskesmas wajib diisi.".into()));
                    return;
                }
                (Some(clean_org), Some(clean_addr), None, None, None, None)
            }
            Role::Pemda => {
                error.set(Some("Peran Pemda tidak tersedia untuk pendaftaran mandiri.".into()));
                return;
            }
        };

        let input = RegisterInput {
            role: selected_role,
            name: clean_name,
            phone: normalized_phone,
            password: secret,
            organization,
            address: addr,
            supervisor_id: sup_id,
            kelurahan_user_id: kel_id,
            rw_code: rw,
            rt_code: rt,
        };

        busy.set(true);
        let client = ctx.client.clone();
        spawn(async move {
            match client.sign_up(&input).await {
                Ok(()) => {
                    busy.set(false);
                    on_registered.call(
                        "Akun berhasil dibuat. Tunggu verifikasi dari yang berwenang sebelum bisa login."
                            .into(),
                    );
                }
                Err(err) => {
                    error.set(Some(err.user_message()));
                    busy.set(false);
                }
            }
        });
    };

    let name_label = match role() {
        Role::Kader => "Nama Kader",
        Role::Puskesmas => "Nama PJ Puskesmas",
        Role::Kelurahan => "Nama PJ Kelurahan",
        Role::Pemda => "Nama Lengkap",
    };

    rsx! {
        div { class: "login-split",
            // Left Pane: Art matching auth/register.blade.php
            div { class: "login-art",
                div { class: "login-orb-top" }
                div { class: "login-orb-bottom" }

                div { class: "login-art-inner",
                    div { class: "login-brand-row",
                        img { class: "login-logo", src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                        span { class: "login-brand-name", "SITUBA" }
                    }

                    h1 { class: "login-headline",
                        "Mulai Langkah"
                        br {}
                        span { "Eliminasi TBC" }
                    }

                    p { class: "login-copy",
                        "Bergabung dengan ekosistem kesehatan terpadu. Akses data real-time, validasi mudah, dan penanganan tepat sasaran."
                    }

                    div { class: "glass-panel", style: "padding:16px 18px;display:flex;align-items:center;gap:12px;",
                        div { class: "benefit-icon pill-emerald",
                            UiIcon { icon: Icon::Group, size: 19 }
                        }
                        span { style: "font-size:13.5px;font-weight:600;color:#374151;",
                            "Kolaborasi Lintas Sektor & Masyarakat"
                        }
                    }
                }
            }

            // Right Pane: Registration Form
            div { class: "login-form-pane", style: "overflow-y:auto;padding-top:28px;padding-bottom:28px;",
                div { class: "login-form-box", style: "max-width:480px;",
                    div { class: "login-mobile-brand",
                        img { class: "login-logo", style: "height:32px;", src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                        span { class: "login-brand-name", style: "font-size:20px;", "SITUBA" }
                    }

                    h2 { class: "login-welcome", "Buat Akun Baru" }
                    p { class: "login-sub", "Silakan isi data berikut untuk mendaftar sebagai mitra kesehatan." }

                    if let Some(message) = error() {
                        div { class: "alert alert-error",
                            UiIcon { icon: Icon::Alert, size: 18 }
                            span { "{message}" }
                        }
                    }

                    form { class: "auth-form", onsubmit: submit,
                        div { class: "field",
                            label { "Daftar Sebagai" }
                            div { class: "role-card-grid",
                                RolePickCard {
                                    title: "Kader TBC",
                                    desc: "Petugas lapangan",
                                    icon: Icon::Stethoscope,
                                    active: role() == Role::Kader,
                                    onclick: move |_| role.set(Role::Kader),
                                }
                                RolePickCard {
                                    title: "Puskesmas",
                                    desc: "Fasilitas kesehatan",
                                    icon: Icon::Hospital,
                                    active: role() == Role::Puskesmas,
                                    onclick: move |_| role.set(Role::Puskesmas),
                                }
                                RolePickCard {
                                    title: "Kelurahan",
                                    desc: "Pemangku wilayah",
                                    icon: Icon::Community,
                                    active: role() == Role::Kelurahan,
                                    onclick: move |_| role.set(Role::Kelurahan),
                                }
                            }
                        }

                        div { class: "field",
                            label { r#for: "reg-name", "{name_label}" }
                            input {
                                id: "reg-name",
                                placeholder: "Masukkan nama lengkap",
                                value: "{name}",
                                oninput: move |e| name.set(e.value()),
                            }
                        }

                        // Role-specific fields
                        match role() {
                            Role::Kader => rsx! {
                                div { class: "alert alert-info", style: "margin-bottom:0;font-size:12.5px;",
                                    UiIcon { icon: Icon::Info, size: 16 }
                                    span { "Lengkapi detail wilayah tugas Anda sebagai Kader TBC." }
                                }
                                div { class: "field",
                                    label { "Kelurahan Bertugas" }
                                    input {
                                        placeholder: "Filter nama kelurahan…",
                                        value: "{kelurahan_search}",
                                        oninput: move |e| kelurahan_search.set(e.value()),
                                    }
                                    select {
                                        value: "{selected_kelurahan_id}",
                                        onchange: move |e| selected_kelurahan_id.set(e.value()),
                                        option { value: "", "Pilih Kelurahan…" }
                                        for opt in kelurahan_options.iter() {
                                            option {
                                                value: "{opt.id}",
                                                selected: opt.id.to_string() == selected_kelurahan_id(),
                                                "{opt.name}"
                                            }
                                        }
                                    }
                                }
                                div { class: "form-grid",
                                    div { class: "field span-6",
                                        label { "RW" }
                                        input {
                                            inputmode: "numeric",
                                            maxlength: "3",
                                            placeholder: "001",
                                            value: "{rw_code}",
                                            oninput: move |e| rw_code.set(digits_only(&e.value()).chars().take(3).collect()),
                                        }
                                    }
                                    div { class: "field span-6",
                                        label { "RT" }
                                        input {
                                            inputmode: "numeric",
                                            maxlength: "3",
                                            placeholder: "005",
                                            value: "{rt_code}",
                                            oninput: move |e| rt_code.set(digits_only(&e.value()).chars().take(3).collect()),
                                        }
                                    }
                                }
                            },
                            Role::Kelurahan => rsx! {
                                div { class: "field",
                                    label { "Nama Kelurahan" }
                                    input {
                                        placeholder: "Contoh: Kelurahan Nusukan",
                                        value: "{org_name}",
                                        oninput: move |e| org_name.set(e.value()),
                                    }
                                }
                                div { class: "field",
                                    label { "Alamat Kantor Kelurahan" }
                                    input {
                                        placeholder: "Alamat lengkap kantor kelurahan",
                                        value: "{address}",
                                        oninput: move |e| address.set(e.value()),
                                    }
                                }
                                div { class: "field",
                                    label { "Puskesmas Pembina" }
                                    input {
                                        placeholder: "Filter nama puskesmas…",
                                        value: "{puskesmas_search}",
                                        oninput: move |e| puskesmas_search.set(e.value()),
                                    }
                                    select {
                                        value: "{selected_puskesmas_id}",
                                        onchange: move |e| selected_puskesmas_id.set(e.value()),
                                        option { value: "", "Pilih Puskesmas Pembina…" }
                                        for opt in puskesmas_options.iter() {
                                            option {
                                                value: "{opt.id}",
                                                selected: opt.id.to_string() == selected_puskesmas_id(),
                                                {opt.organization.as_deref().filter(|s| !s.is_empty()).unwrap_or(&opt.name)}
                                            }
                                        }
                                    }
                                }
                            },
                            Role::Puskesmas => rsx! {
                                div { class: "field",
                                    label { "Nama Puskesmas" }
                                    input {
                                        placeholder: "Contoh: Puskesmas Gilingan",
                                        value: "{org_name}",
                                        oninput: move |e| org_name.set(e.value()),
                                    }
                                }
                                div { class: "field",
                                    label { "Alamat Puskesmas" }
                                    input {
                                        placeholder: "Alamat lengkap puskesmas",
                                        value: "{address}",
                                        oninput: move |e| address.set(e.value()),
                                    }
                                }
                            },
                            Role::Pemda => rsx! {},
                        }

                        div { class: "field",
                            label { r#for: "reg-phone", "Nomor WhatsApp" }
                            div { class: "input-icon-wrap",
                                span { class: "input-leading-icon", UiIcon { icon: Icon::Phone, size: 16 } }
                                input {
                                    id: "reg-phone",
                                    class: "input-has-leading",
                                    r#type: "tel",
                                    inputmode: "tel",
                                    placeholder: "08xxxxxxxxxx",
                                    value: "{phone}",
                                    oninput: move |e| phone.set(e.value()),
                                }
                            }
                        }

                        div { class: "form-grid",
                            div { class: "field span-6",
                                label { r#for: "reg-pass", "Password" }
                                div { class: "input-icon-wrap",
                                    input {
                                        id: "reg-pass",
                                        class: "input-has-trailing",
                                        r#type: if show_pass() { "text" } else { "password" },
                                        placeholder: "Minimal 6 karakter",
                                        value: "{password}",
                                        oninput: move |e| password.set(e.value()),
                                    }
                                    button {
                                        class: "input-trailing-btn",
                                        r#type: "button",
                                        onclick: move |_| show_pass.set(!show_pass()),
                                        if show_pass() {
                                            UiIcon { icon: Icon::EyeOff, size: 16 }
                                        } else {
                                            UiIcon { icon: Icon::Eye, size: 16 }
                                        }
                                    }
                                }
                            }
                            div { class: "field span-6",
                                label { r#for: "reg-confirm", "Konfirmasi" }
                                div { class: "input-icon-wrap",
                                    input {
                                        id: "reg-confirm",
                                        class: "input-has-trailing",
                                        r#type: if show_confirm() { "text" } else { "password" },
                                        placeholder: "Ulangi password",
                                        value: "{password_confirm}",
                                        oninput: move |e| password_confirm.set(e.value()),
                                    }
                                    button {
                                        class: "input-trailing-btn",
                                        r#type: "button",
                                        onclick: move |_| show_confirm.set(!show_confirm()),
                                        if show_confirm() {
                                            UiIcon { icon: Icon::EyeOff, size: 16 }
                                        } else {
                                            UiIcon { icon: Icon::Eye, size: 16 }
                                        }
                                    }
                                }
                            }
                        }

                        button {
                            class: "btn btn-dark",
                            style: "width:100%;padding:13px 16px;margin-top:6px;font-size:14px;",
                            r#type: "submit",
                            disabled: busy(),
                            UiIcon { icon: Icon::UserPlus, size: 17 }
                            span { if busy() { "Mendaftarkan…" } else { "Daftar Sekarang" } }
                        }
                    }

                    p { class: "login-foot",
                        "Sudah punya akun? "
                        button {
                            class: "btn-link",
                            r#type: "button",
                            onclick: move |_| on_back.call(()),
                            "Masuk"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RolePickCard(
    title: &'static str,
    desc: &'static str,
    icon: Icon,
    active: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: if active { "role-card active" } else { "role-card" },
            r#type: "button",
            onclick: move |e| onclick.call(e),
            span { class: "role-card-icon", UiIcon { icon, size: 18 } }
            span { class: "role-card-title", "{title}" }
            span { class: "role-card-desc", "{desc}" }
        }
    }
}

fn digits_only(value: &str) -> String {
    value.chars().filter(|c| c.is_ascii_digit()).collect()
}

fn pad3(digits: &str) -> String {
    if digits.len() < 3 {
        format!("{:0>3}", digits)
    } else {
        digits.chars().take(3).collect()
    }
}
