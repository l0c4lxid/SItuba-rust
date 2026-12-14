use dioxus::prelude::*;
use situba_core::auth::display_phone;
use situba_core::{Profile, Role, PAGE_SIZE};
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{fmt_date_short_id, initials, text_or_dash, ErrorBox, Loading};
use crate::ui::icons::{Icon, UiIcon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirectoryKind {
    Kaders,
    KelurahanBinaan,
    AllUsers,
}

#[component]
pub fn KaderList() -> Element {
    rsx! {
        ProfileDirectory {
            kind: DirectoryKind::Kaders,
            title: "Data Kader Mitra".to_string(),
            subtitle: "Daftar kader yang bekerja sama di wilayah kerja Anda.".to_string(),
            empty_text: "Belum ada kader mitra yang terhubung.".to_string(),
            allow_role_filter: false,
            allow_toggle_active: true,
        }
    }
}

#[component]
pub fn KelurahanBinaanList() -> Element {
    rsx! {
        ProfileDirectory {
            kind: DirectoryKind::KelurahanBinaan,
            title: "Kelurahan Binaan".to_string(),
            subtitle: "Daftar kelurahan yang terhubung ke puskesmas ini.".to_string(),
            empty_text: "Belum ada kelurahan binaan terhubung.".to_string(),
            allow_role_filter: false,
            allow_toggle_active: false,
        }
    }
}

#[component]
pub fn UserManagement() -> Element {
    rsx! {
        ProfileDirectory {
            kind: DirectoryKind::AllUsers,
            title: "Verifikasi Pengguna SITUBA".to_string(),
            subtitle: "Kelola status aktif pengguna Pemda, Puskesmas, Kelurahan, dan Kader.".to_string(),
            empty_text: "Belum ada data pengguna.".to_string(),
            allow_role_filter: true,
            allow_toggle_active: true,
        }
    }
}

#[component]
fn ProfileDirectory(
    kind: DirectoryKind,
    title: String,
    subtitle: String,
    empty_text: String,
    allow_role_filter: bool,
    allow_toggle_active: bool,
) -> Element {
    let ctx = use_context::<AppContext>();
    let client = ctx.client.clone();
    let token = ctx.token().unwrap_or_default();
    let my_id = ctx.profile.cloned().map(|p| p.id).unwrap_or_default();
    let my_role = ctx.profile.cloned().map(|p| p.role).unwrap_or(Role::Kader);
    let notice = ctx.notice;

    let mut query = use_signal(String::new);
    let mut role_filter = use_signal(|| "all".to_string());
    let mut page = use_signal(|| 0usize);
    let mut refresh = use_signal(|| 0u32);
    let mut busy_id = use_signal(|| None::<Uuid>);

    let data_client = client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let _ = refresh();
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            client
                .managed_profiles(&token)
                .await
                .map_err(|e| e.user_message())
        }
    });

    let rows_opt = data.cloned();
    let all_rows: Vec<Profile> = rows_opt
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .cloned()
        .unwrap_or_default();

    let scoped_all: Vec<Profile> = all_rows
        .into_iter()
        .filter(|p| match kind {
            DirectoryKind::KelurahanBinaan => {
                p.role == Role::Kelurahan && p.supervisor_id == Some(my_id)
            }
            DirectoryKind::Kaders => match my_role {
                Role::Puskesmas => p.role == Role::Kader && p.supervisor_id == Some(my_id),
                Role::Kelurahan => p.role == Role::Kader && p.kelurahan_user_id == Some(my_id),
                Role::Pemda => p.role == Role::Kader,
                Role::Kader => false,
            },
            DirectoryKind::AllUsers => true,
        })
        .collect();

    let stats_total = scoped_all.len();
    let stats_active = scoped_all.iter().filter(|p| p.is_active).count();
    let stats_inactive = stats_total.saturating_sub(stats_active);

    let scoped: Vec<Profile> = scoped_all
        .into_iter()
        .filter(|p| {
            if !allow_role_filter || role_filter() == "all" {
                true
            } else {
                p.role.as_str() == role_filter()
            }
        })
        .filter(|p| matches_profile(p, &query()))
        .collect();

    let total = scoped.len();
    let pages = total.div_ceil(PAGE_SIZE).max(1);
    let current = page().min(pages - 1);
    let start = current * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(total);

    let toggle = move |id: Uuid, current_active: bool| {
        if busy_id().is_some() {
            return;
        }
        busy_id.set(Some(id));
        let client = client.clone();
        let token = token.clone();
        let mut notice = notice;
        spawn(async move {
            match client.set_profile_active(&token, id, !current_active).await {
                Ok(updated) => {
                    let state_label = if updated.is_active {
                        "diaktifkan"
                    } else {
                        "dinonaktifkan"
                    };
                    notice.set(Some(format!(
                        "Akun {} berhasil {state_label}.",
                        updated.name
                    )));
                    refresh.set(refresh() + 1);
                }
                Err(error) => {
                    notice.set(Some(error.user_message()));
                }
            }
            busy_id.set(None);
        });
    };

    rsx! {
        div { class: "glass-card",
            div { class: "card-head",
                div {
                    h3 { class: "card-title", "{title}" }
                    p { class: "card-sub", "{subtitle} ({total} akun)" }
                }
                div { class: "toolbar",
                    if allow_role_filter {
                        select {
                            style: "width:auto;min-width:155px;",
                            value: "{role_filter}",
                            onchange: move |e| {
                                role_filter.set(e.value());
                                page.set(0);
                            },
                            option { value: "all", "Semua Peran" }
                            option { value: "kader", "Kader" }
                            option { value: "kelurahan", "Kelurahan" }
                            option { value: "puskesmas", "Puskesmas" }
                            option { value: "pemda", "Pemda" }
                        }
                    }
                    div { class: "search-wrap",
                        span { class: "search-icon", UiIcon { icon: Icon::Search, size: 16 } }
                        input {
                            placeholder: "Cari nama, HP, NIK, organisasi…",
                            value: "{query}",
                            oninput: move |e| {
                                query.set(e.value());
                                page.set(0);
                            },
                        }
                    }
                }
            }

            if kind == DirectoryKind::KelurahanBinaan {
                div { class: "stat-mini-grid-3",
                    div { class: "mini-stat mini-glass",
                        p { class: "mini-stat-label", "Total kelurahan" }
                        h5 { class: "mini-stat-value", "{stats_total}" }
                    }
                    div { class: "mini-stat mini-green",
                        p { class: "mini-stat-label", "Aktif" }
                        h5 { class: "mini-stat-value", style: "color:#059669;", "{stats_active}" }
                    }
                    div { class: "mini-stat mini-amber",
                        p { class: "mini-stat-label", "Nonaktif" }
                        h5 { class: "mini-stat-value", style: "color:#d97706;", "{stats_inactive}" }
                    }
                }
            }

            match rows_opt {
                None => rsx! { Loading {} },
                Some(Err(message)) => rsx! { ErrorBox { message } },
                Some(Ok(_)) => rsx! {
                    if total == 0 {
                        div { class: "empty",
                            div { class: "empty-icon", UiIcon { icon: Icon::Group, size: 24 } }
                            if query().is_empty() {
                                "{empty_text}"
                            } else {
                                "Tidak ada akun yang cocok dengan pencarian."
                            }
                        }
                    } else {
                        div {
                            class: "table-scroll",
                            tabindex: 0,
                            role: "region",
                            "aria-label": "Tabel direktori akun",
                            table { class: "glass-table",
                                thead {
                                    tr {
                                        th { style: "text-align:center;width:54px;", "No" }
                                        th { "Nama" }
                                        th { "Peran & Organisasi" }
                                        th { "Kontak & Wilayah" }
                                        th { style: "text-align:center;", "Dibuat" }
                                        th { style: "text-align:center;", "Status" }
                                        if allow_toggle_active {
                                            th { style: "text-align:center;", "Aksi" }
                                        }
                                    }
                                }
                                tbody {
                                    for (idx, p) in scoped[start..end].iter().enumerate() {
                                        {
                                            let row_no = start + idx + 1;
                                            let is_self = p.id == my_id;
                                            let is_busy = busy_id() == Some(p.id);
                                            rsx! {
                                                tr {
                                                    td { style: "text-align:center;font-weight:700;color:#6b7280;", "{row_no}" }
                                                    td {
                                                        div { style: "display:flex;align-items:center;gap:10px;",
                                                            div { class: "avatar-sm", style: "width:32px;height:32px;font-size:11px;", "{initials(&p.name)}" }
                                                            div {
                                                                div { class: "cell-main", "{p.name}" }
                                                                div { class: "cell-sub", "{text_or_dash(p.notes.as_deref())}" }
                                                            }
                                                        }
                                                    }
                                                    td {
                                                        span { class: "badge badge-info", "{p.role.label()}" }
                                                        div { class: "cell-sub", "{text_or_dash(p.organization.as_deref())}" }
                                                    }
                                                    td {
                                                        div { style: "font-weight:600;color:#374151;", "{display_phone(&p.phone)}" }
                                                        div { class: "cell-sub",
                                                            {p.area().unwrap_or_else(|| text_or_dash(p.address.as_deref()))}
                                                        }
                                                    }
                                                    td { style: "text-align:center;",
                                                        span { class: "cell-sub", "{fmt_date_short_id(p.created_at)}" }
                                                    }
                                                    td { style: "text-align:center;",
                                                        if p.is_active {
                                                            span { class: "badge badge-ok", "Aktif" }
                                                        } else {
                                                            span { class: "badge badge-warn", "Tidak Aktif" }
                                                        }
                                                    }
                                                    if allow_toggle_active {
                                                        td { style: "text-align:center;",
                                                            if !is_self {
                                                                button {
                                                                    class: if p.is_active { "pill-toggle is-on" } else { "pill-toggle" },
                                                                    r#type: "button",
                                                                    disabled: is_busy,
                                                                    title: if p.is_active { "Nonaktifkan" } else { "Aktifkan" },
                                                                    "aria-label": if p.is_active { "Nonaktifkan akun" } else { "Aktifkan akun" },
                                                                    onclick: {
                                                                        let id = p.id;
                                                                        let active = p.is_active;
                                                                        let mut toggle = toggle.clone();
                                                                        move |_| toggle(id, active)
                                                                    },
                                                                    span { class: "pill-toggle-knob" }
                                                                }
                                                            } else {
                                                                span { class: "cell-sub", "Akun Anda" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "pager-glass",
                            span {
                                "Menampilkan "
                                strong { "{start + 1}" }
                                " - "
                                strong { "{end}" }
                                " dari "
                                strong { "{total}" }
                                " akun"
                            }
                            div { class: "pager-pills",
                                button {
                                    class: "page-pill",
                                    r#type: "button",
                                    disabled: current == 0,
                                    onclick: move |_| page.set(current.saturating_sub(1)),
                                    "‹"
                                }
                                span { class: "page-pill active", "{current + 1} / {pages}" }
                                button {
                                    class: "page-pill",
                                    r#type: "button",
                                    disabled: current + 1 >= pages,
                                    onclick: move |_| page.set((current + 1).min(pages - 1)),
                                    "›"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn matches_profile(p: &Profile, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let phone = display_phone(&p.phone);
    let haystack = [
        p.name.as_str(),
        phone.as_str(),
        p.nik.as_deref().unwrap_or(""),
        p.organization.as_deref().unwrap_or(""),
        p.address.as_deref().unwrap_or(""),
        p.rw_code.as_deref().unwrap_or(""),
        p.rt_code.as_deref().unwrap_or(""),
    ];
    haystack.iter().any(|v| v.to_lowercase().contains(&q))
}
