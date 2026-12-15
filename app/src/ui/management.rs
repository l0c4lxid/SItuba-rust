use dioxus::prelude::*;
use serde_json::json;
use situba_core::auth::display_phone;
use situba_core::screening::{is_suspect, unique_patient_count};
use situba_core::{Profile, Role, Screening, PAGE_SIZE};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{
    fmt_date_short_id, fmt_datetime_id, initials, save_export, text_or_dash, ErrorBox, Loading,
    StatusBadge,
};
use crate::ui::icons::{Icon, UiIcon};
use crate::ui::shell::Screen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirectoryKind {
    Kaders,
    KelurahanBinaan,
    AllUsers,
}

#[component]
pub fn KaderList(nav: Signal<Screen>) -> Element {
    rsx! {
        ProfileDirectory {
            kind: DirectoryKind::Kaders,
            title: "Data Kader Mitra".to_string(),
            subtitle: "Daftar kader yang bekerja sama di wilayah kerja Anda.".to_string(),
            empty_text: "Belum ada kader mitra yang terhubung.".to_string(),
            allow_role_filter: false,
            allow_toggle_active: true,
            nav,
        }
    }
}

#[component]
pub fn KelurahanBinaanList(nav: Signal<Screen>) -> Element {
    rsx! {
        ProfileDirectory {
            kind: DirectoryKind::KelurahanBinaan,
            title: "Kelurahan Binaan".to_string(),
            subtitle: "Daftar kelurahan yang terhubung atau mengajukan kemitraan ke puskesmas ini.".to_string(),
            empty_text: "Belum ada kelurahan binaan terhubung.".to_string(),
            allow_role_filter: false,
            allow_toggle_active: false,
            nav,
        }
    }
}

#[component]
pub fn UserManagement(nav: Signal<Screen>) -> Element {
    rsx! {
        ProfileDirectory {
            kind: DirectoryKind::AllUsers,
            title: "Verifikasi Pengguna SITUBA".to_string(),
            subtitle: "Kelola status aktif pengguna Pemda, Puskesmas, Kelurahan, dan Kader.".to_string(),
            empty_text: "Belum ada data pengguna.".to_string(),
            allow_role_filter: true,
            allow_toggle_active: true,
            nav,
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
    nav: Signal<Screen>,
) -> Element {
    let ctx = use_context::<AppContext>();
    let client = ctx.client.clone();
    let token = ctx.token().unwrap_or_default();
    let my_profile = ctx.profile.cloned();
    let my_id = my_profile.as_ref().map(|p| p.id).unwrap_or_default();
    let my_role = my_profile.as_ref().map(|p| p.role).unwrap_or(Role::Kader);
    let my_supervisor_id = my_profile.as_ref().and_then(|p| p.supervisor_id);
    let notice = ctx.notice;

    let mut query = use_signal(String::new);
    let mut role_filter = use_signal(|| "all".to_string());
    let mut bulk_status = use_signal(|| "active".to_string());
    let mut confirm_bulk = use_signal(|| false);
    let mut confirm_detach_kel = use_signal(|| None::<(Uuid, String)>);
    let mut page = use_signal(|| 0usize);
    let mut refresh = use_signal(|| 0u32);
    let mut busy_id = use_signal(|| None::<Uuid>);
    let mut bulk_busy = use_signal(|| false);
    let mut exporting = use_signal(|| false);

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

    let binaan_kel_ids: HashSet<Uuid> = all_rows
        .iter()
        .filter(|p| p.role == Role::Kelurahan && p.supervisor_id == Some(my_id))
        .map(|p| p.id)
        .collect();

    let scoped_all: Vec<Profile> = all_rows
        .into_iter()
        .filter(|p| match kind {
            DirectoryKind::KelurahanBinaan => {
                p.role == Role::Kelurahan
                    && (p.supervisor_id == Some(my_id) || p.pending_supervisor_id == Some(my_id))
            }
            DirectoryKind::Kaders => match my_role {
                Role::Puskesmas => {
                    p.role == Role::Kader
                        && match p.kelurahan_user_id {
                            Some(kid) => binaan_kel_ids.contains(&kid),
                            None => p.supervisor_id == Some(my_id),
                        }
                }
                Role::Kelurahan => p.role == Role::Kader && p.kelurahan_user_id == Some(my_id),
                Role::Pemda => p.role == Role::Kader,
                Role::Kader => false,
            },
            DirectoryKind::AllUsers => p.role != Role::Pemda,
        })
        .collect();

    let stats_total = scoped_all.len();
    let stats_active = scoped_all
        .iter()
        .filter(|p| match kind {
            DirectoryKind::KelurahanBinaan => p.supervisor_id == Some(my_id),
            _ => p.is_active,
        })
        .count();
    let stats_pending = scoped_all
        .iter()
        .filter(|p| match kind {
            DirectoryKind::KelurahanBinaan => {
                p.pending_supervisor_id == Some(my_id) && p.supervisor_id != Some(my_id)
            }
            _ => !p.is_active,
        })
        .count();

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

    let toggle_client = client.clone();
    let toggle_token = token.clone();
    let toggle = move |id: Uuid, current_active: bool, existing_sup: Option<Uuid>| {
        if busy_id().is_some() {
            return;
        }
        busy_id.set(Some(id));
        let client = toggle_client.clone();
        let token = toggle_token.clone();
        let mut notice = notice;
        let sync_sup = if !current_active && existing_sup.is_none() {
            match my_role {
                Role::Puskesmas => Some(my_id),
                Role::Kelurahan => my_supervisor_id,
                _ => None,
            }
        } else {
            None
        };
        spawn(async move {
            let res = if kind == DirectoryKind::Kaders {
                client
                    .set_kader_active(&token, id, !current_active, sync_sup)
                    .await
            } else {
                client.set_profile_active(&token, id, !current_active).await
            };
            match res {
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

    let approve_client = client.clone();
    let approve_token = token.clone();
    let approve_kelurahan = move |kel_id: Uuid| {
        if busy_id().is_some() {
            return;
        }
        busy_id.set(Some(kel_id));
        let client = approve_client.clone();
        let token = approve_token.clone();
        let mut notice = notice;
        spawn(async move {
            match client.approve_partnership(&token, kel_id, my_id).await {
                Ok(updated) => {
                    notice.set(Some(format!(
                        "Permintaan kemitraan {} disetujui.",
                        updated.name
                    )));
                    refresh.set(refresh() + 1);
                }
                Err(err) => notice.set(Some(err.user_message())),
            }
            busy_id.set(None);
        });
    };

    let detach_client = client.clone();
    let detach_token = token.clone();
    let do_detach_kel = move |_| {
        let Some((kel_id, kel_name)) = confirm_detach_kel() else {
            return;
        };
        if busy_id().is_some() {
            return;
        }
        busy_id.set(Some(kel_id));
        let client = detach_client.clone();
        let token = detach_token.clone();
        let mut notice = notice;
        spawn(async move {
            match client.detach_partnership(&token, kel_id).await {
                Ok(_) => {
                    notice.set(Some(format!(
                        "{kel_name} telah dilepas dari kemitraan."
                    )));
                    confirm_detach_kel.set(None);
                    refresh.set(refresh() + 1);
                }
                Err(err) => {
                    notice.set(Some(err.user_message()));
                    confirm_detach_kel.set(None);
                }
            }
            busy_id.set(None);
        });
    };

    let bulk_client = client.clone();
    let bulk_token = token.clone();
    let do_bulk_apply = move |_| {
        if bulk_busy() {
            return;
        }
        bulk_busy.set(true);
        let target_active = bulk_status() == "active";
        let filter_role = match role_filter().as_str() {
            "kader" => Some(Role::Kader),
            "kelurahan" => Some(Role::Kelurahan),
            "puskesmas" => Some(Role::Puskesmas),
            _ => None,
        };
        let client = bulk_client.clone();
        let token = bulk_token.clone();
        let mut notice = notice;
        spawn(async move {
            match client
                .bulk_set_profiles_active(&token, filter_role, target_active)
                .await
            {
                Ok(updated) => {
                    notice.set(Some(format!(
                        "{} akun berhasil {}.",
                        updated.len(),
                        if target_active { "diaktifkan" } else { "dinonaktifkan" }
                    )));
                    confirm_bulk.set(false);
                    refresh.set(refresh() + 1);
                }
                Err(err) => {
                    notice.set(Some(err.user_message()));
                    confirm_bulk.set(false);
                }
            }
            bulk_busy.set(false);
        });
    };

    let export_kaders = scoped.clone();
    let export_filename = format!(
        "kader-{}-{}.xlsx",
        my_role.as_str(),
        chrono::Local::now().format("%Y%m%d-%H%M")
    );
    let do_export_kaders = move |_| {
        if exporting() {
            return;
        }
        exporting.set(true);
        let rows = export_kaders.clone();
        let filename = export_filename.clone();
        let mut notice = notice;
        spawn(async move {
            match situba_core::export::export_kaders_workbook(&rows) {
                Ok(bytes) => match save_export(&filename, &bytes) {
                    Ok(path) => notice.set(Some(format!("Ekspor kader tersimpan: {path}"))),
                    Err(error) if error == "Penyimpanan dibatalkan." => {}
                    Err(error) => notice.set(Some(format!("Gagal menyimpan ekspor: {error}"))),
                },
                Err(error) => notice.set(Some(error.user_message())),
            }
            exporting.set(false);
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
                    if kind == DirectoryKind::Kaders {
                        button {
                            class: "glass-button",
                            r#type: "button",
                            disabled: exporting() || scoped.is_empty(),
                            onclick: do_export_kaders,
                            UiIcon { icon: Icon::FileExcel, size: 17 }
                            span { if exporting() { "Menyiapkan…" } else { "Export Excel" } }
                        }
                    }
                    if allow_role_filter {
                        select {
                            class: "filter-select",
                            value: "{role_filter}",
                            onchange: move |e| {
                                role_filter.set(e.value());
                                page.set(0);
                            },
                            option { value: "all", "Semua Peran" }
                            option { value: "kader", "Kader" }
                            option { value: "kelurahan", "Kelurahan" }
                            option { value: "puskesmas", "Puskesmas" }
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
                    if kind == DirectoryKind::AllUsers {
                        select {
                            class: "filter-select",
                            value: "{bulk_status}",
                            onchange: move |e| bulk_status.set(e.value()),
                            option { value: "active", "Aktifkan Semua" }
                            option { value: "inactive", "Nonaktifkan Semua" }
                        }
                        button {
                            class: "btn btn-dark",
                            r#type: "button",
                            disabled: bulk_busy() || total == 0,
                            onclick: move |_| confirm_bulk.set(true),
                            "Terapkan Massal"
                        }
                    }
                }
            }

            if confirm_bulk() {
                div { class: "alert alert-warn", style: "justify-content:space-between;align-items:center;",
                    span {
                        {format!(
                            "Terapkan {} untuk {} pengguna sesuai filter peran saat ini?",
                            if bulk_status() == "active" { "Aktifkan Semua" } else { "Nonaktifkan Semua" },
                            if role_filter() == "all" { "semua".to_string() } else { role_filter() }
                        )}
                    }
                    div { class: "toolbar",
                        button {
                            class: "btn btn-sm btn-primary",
                            r#type: "button",
                            disabled: bulk_busy(),
                            onclick: do_bulk_apply,
                            if bulk_busy() { "Memproses…" } else { "Ya, terapkan" }
                        }
                        button {
                            class: "btn btn-sm",
                            r#type: "button",
                            onclick: move |_| confirm_bulk.set(false),
                            "Batal"
                        }
                    }
                }
            }

            if let Some((_, ref kel_name)) = confirm_detach_kel() {
                div { class: "alert alert-error", style: "justify-content:space-between;align-items:center;",
                    span { "Lepas kemitraan {kel_name}? Kelurahan dapat memilih puskesmas induk baru." }
                    div { class: "toolbar",
                        button {
                            class: "btn btn-sm btn-danger",
                            r#type: "button",
                            onclick: do_detach_kel,
                            "Ya, lepas"
                        }
                        button {
                            class: "btn btn-sm",
                            r#type: "button",
                            onclick: move |_| confirm_detach_kel.set(None),
                            "Batal"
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
                        p { class: "mini-stat-label", "Menunggu persetujuan" }
                        h5 { class: "mini-stat-value", style: "color:#d97706;", "{stats_pending}" }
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
                            class: "table-scroll desktop-only-table",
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
                                        th { style: "text-align:center;", "Aksi" }
                                    }
                                }
                                tbody {
                                    for (idx, p) in scoped[start..end].iter().enumerate() {
                                        {
                                            let row_no = start + idx + 1;
                                            let pid = p.id;
                                            let is_self = pid == my_id;
                                            let is_busy = busy_id() == Some(pid);
                                            let is_kel_active = p.supervisor_id == Some(my_id);
                                            let is_kel_pending = p.pending_supervisor_id == Some(my_id) && !is_kel_active;
                                            let pname = p.name.clone();

                                            rsx! {
                                                tr {
                                                    td { style: "text-align:center;font-weight:700;color:#6b7280;", "{row_no}" }
                                                    td {
                                                        div { style: "display:flex;align-items:center;gap:10px;",
                                                            div { class: "avatar-sm", style: "width:32px;height:32px;font-size:11px;", "{initials(&p.name)}" }
                                                            div {
                                                                if kind == DirectoryKind::Kaders {
                                                                    button {
                                                                        class: "cell-link",
                                                                        r#type: "button",
                                                                        onclick: move |_| nav.set(Screen::KaderDetail(pid)),
                                                                        "{p.name}"
                                                                    }
                                                                } else if kind == DirectoryKind::AllUsers {
                                                                    button {
                                                                        class: "cell-link",
                                                                        r#type: "button",
                                                                        onclick: move |_| nav.set(Screen::UserDetail(pid)),
                                                                        "{p.name}"
                                                                    }
                                                                } else if kind == DirectoryKind::KelurahanBinaan && is_kel_active {
                                                                    button {
                                                                        class: "cell-link",
                                                                        r#type: "button",
                                                                        onclick: move |_| nav.set(Screen::KelurahanDetail(pid)),
                                                                        "{p.name}"
                                                                    }
                                                                } else {
                                                                    div { class: "cell-main", "{p.name}" }
                                                                }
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
                                                        if kind == DirectoryKind::KelurahanBinaan {
                                                            if is_kel_active {
                                                                if p.is_active {
                                                                    span { class: "badge badge-ok", "Aktif" }
                                                                } else {
                                                                    span { class: "badge badge-warn", "Akun Belum Aktif" }
                                                                }
                                                            } else if is_kel_pending {
                                                                span { class: "badge badge-warn", "Menunggu" }
                                                            } else {
                                                                span { class: "badge badge-info", "Tidak aktif" }
                                                            }
                                                        } else if p.is_active {
                                                            span { class: "badge badge-ok", "Aktif" }
                                                        } else {
                                                            span { class: "badge badge-warn", "Tidak Aktif" }
                                                        }
                                                    }
                                                    td { style: "text-align:center;",
                                                        div { class: "row-actions", style: "justify-content:center;",
                                                            if kind == DirectoryKind::KelurahanBinaan {
                                                                if is_kel_active {
                                                                    button {
                                                                        class: "btn btn-sm",
                                                                        r#type: "button",
                                                                        onclick: move |_| nav.set(Screen::KelurahanDetail(pid)),
                                                                        "Detail"
                                                                    }
                                                                    button {
                                                                        class: "btn btn-sm btn-danger",
                                                                        r#type: "button",
                                                                        disabled: is_busy,
                                                                        onclick: move |_| confirm_detach_kel.set(Some((pid, pname.clone()))),
                                                                        "Lepas"
                                                                    }
                                                                } else if is_kel_pending {
                                                                    button {
                                                                        class: "btn btn-sm btn-primary",
                                                                        r#type: "button",
                                                                        disabled: is_busy,
                                                                        onclick: {
                                                                            let mut app = approve_kelurahan.clone();
                                                                            move |_| app(pid)
                                                                        },
                                                                        UiIcon { icon: Icon::Check, size: 14 }
                                                                        span { "Setujui" }
                                                                    }
                                                                }
                                                            } else {
                                                                if kind == DirectoryKind::Kaders {
                                                                    button {
                                                                        class: "btn btn-sm",
                                                                        r#type: "button",
                                                                        onclick: move |_| nav.set(Screen::KaderDetail(pid)),
                                                                        "Detail"
                                                                    }
                                                                } else if kind == DirectoryKind::AllUsers {
                                                                    button {
                                                                        class: "btn btn-sm",
                                                                        r#type: "button",
                                                                        onclick: move |_| nav.set(Screen::UserDetail(pid)),
                                                                        "Detail"
                                                                    }
                                                                }
                                                                if allow_toggle_active && !is_self {
                                                                    button {
                                                                        class: if p.is_active { "pill-toggle is-on" } else { "pill-toggle" },
                                                                        r#type: "button",
                                                                        disabled: is_busy,
                                                                        title: if p.is_active { "Nonaktifkan" } else { "Aktifkan" },
                                                                        "aria-label": if p.is_active { "Nonaktifkan akun" } else { "Aktifkan akun" },
                                                                        onclick: {
                                                                            let active = p.is_active;
                                                                            let sup = p.supervisor_id;
                                                                            let mut toggle = toggle.clone();
                                                                            move |_| toggle(pid, active, sup)
                                                                        },
                                                                        span { class: "pill-toggle-knob" }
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
                            }
                        }

                        div { class: "mobile-card-list",
                            for (idx, p) in scoped[start..end].iter().enumerate() {
                                {
                                    let row_no = start + idx + 1;
                                    let pid = p.id;
                                    let is_self = pid == my_id;
                                    let is_busy = busy_id() == Some(pid);
                                    let is_kel_active = p.supervisor_id == Some(my_id);
                                    let is_kel_pending = p.pending_supervisor_id == Some(my_id) && !is_kel_active;
                                    let pname = p.name.clone();
                                    let area_label = p.area().unwrap_or_else(|| text_or_dash(p.address.as_deref()));

                                    rsx! {
                                        div { key: "m-prof-{pid}", class: "mobile-card",
                                            div { class: "mobile-card-top",
                                                div { style: "display:flex;align-items:center;gap:10px;min-width:0;",
                                                    div { class: "avatar-sm", style: "width:34px;height:34px;font-size:11px;", "{initials(&p.name)}" }
                                                    div { style: "min-width:0;",
                                                        if kind == DirectoryKind::Kaders {
                                                            button {
                                                                class: "cell-link",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::KaderDetail(pid)),
                                                                "#{row_no} · {p.name}"
                                                            }
                                                        } else if kind == DirectoryKind::AllUsers {
                                                            button {
                                                                class: "cell-link",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::UserDetail(pid)),
                                                                "#{row_no} · {p.name}"
                                                            }
                                                        } else if kind == DirectoryKind::KelurahanBinaan && is_kel_active {
                                                            button {
                                                                class: "cell-link",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::KelurahanDetail(pid)),
                                                                "#{row_no} · {p.name}"
                                                            }
                                                        } else {
                                                            div { class: "cell-main", "#{row_no} · {p.name}" }
                                                        }
                                                        div { class: "cell-sub", "{display_phone(&p.phone)} · {text_or_dash(p.organization.as_deref())}" }
                                                    }
                                                }
                                                if kind == DirectoryKind::KelurahanBinaan {
                                                    if is_kel_active {
                                                        if p.is_active {
                                                            span { class: "badge badge-ok", "Aktif" }
                                                        } else {
                                                            span { class: "badge badge-warn", "Akun Belum Aktif" }
                                                        }
                                                    } else if is_kel_pending {
                                                        span { class: "badge badge-warn", "Menunggu" }
                                                    } else {
                                                        span { class: "badge badge-info", "Tidak aktif" }
                                                    }
                                                } else if p.is_active {
                                                    span { class: "badge badge-ok", "Aktif" }
                                                } else {
                                                    span { class: "badge badge-warn", "Tidak Aktif" }
                                                }
                                            }
                                            div { class: "mobile-card-meta",
                                                span { class: "badge badge-info", "{p.role.label()}" }
                                                span { "{area_label}" }
                                            }
                                            div { class: "mobile-card-foot",
                                                span { class: "cell-sub", "Dibuat {fmt_date_short_id(p.created_at)}" }
                                                div { class: "row-actions",
                                                    if kind == DirectoryKind::KelurahanBinaan {
                                                        if is_kel_active {
                                                            button {
                                                                class: "btn btn-sm",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::KelurahanDetail(pid)),
                                                                "Detail"
                                                            }
                                                            button {
                                                                class: "btn btn-sm btn-danger",
                                                                r#type: "button",
                                                                disabled: is_busy,
                                                                onclick: move |_| confirm_detach_kel.set(Some((pid, pname.clone()))),
                                                                "Lepas"
                                                            }
                                                        } else if is_kel_pending {
                                                            button {
                                                                class: "btn btn-sm btn-primary",
                                                                r#type: "button",
                                                                disabled: is_busy,
                                                                onclick: {
                                                                    let mut app = approve_kelurahan.clone();
                                                                    move |_| app(pid)
                                                                },
                                                                UiIcon { icon: Icon::Check, size: 14 }
                                                                span { "Setujui" }
                                                            }
                                                        }
                                                    } else {
                                                        if kind == DirectoryKind::Kaders {
                                                            button {
                                                                class: "btn btn-sm",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::KaderDetail(pid)),
                                                                "Detail"
                                                            }
                                                        } else if kind == DirectoryKind::AllUsers {
                                                            button {
                                                                class: "btn btn-sm",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::UserDetail(pid)),
                                                                "Detail"
                                                            }
                                                        }
                                                        if allow_toggle_active && !is_self {
                                                            button {
                                                                class: if p.is_active { "pill-toggle is-on" } else { "pill-toggle" },
                                                                r#type: "button",
                                                                disabled: is_busy,
                                                                title: if p.is_active { "Nonaktifkan" } else { "Aktifkan" },
                                                                "aria-label": if p.is_active { "Nonaktifkan akun" } else { "Aktifkan akun" },
                                                                onclick: {
                                                                    let active = p.is_active;
                                                                    let sup = p.supervisor_id;
                                                                    let mut toggle = toggle.clone();
                                                                    move |_| toggle(pid, active, sup)
                                                                },
                                                                span { class: "pill-toggle-knob" }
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

// ====================================================== Puskesmas: KelurahanBinaanDetail

#[derive(Clone, Copy, PartialEq, Eq)]
enum KelSort {
    Date,
    Name,
    Address,
}

#[component]
pub fn KelurahanBinaanDetail(kelurahan_id: Uuid, nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();

    let mut search = use_signal(String::new);
    let mut sort_col = use_signal(|| KelSort::Date);
    let mut sort_asc = use_signal(|| false);
    let mut page = use_signal(|| 0usize);

    let data_client = ctx.client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            let kel = client
                .profile(&token, kelurahan_id)
                .await
                .map_err(|e| e.user_message())?;
            let profiles = client
                .managed_profiles(&token)
                .await
                .map_err(|e| e.user_message())?;
            let screenings = client
                .all_screenings(&token)
                .await
                .map_err(|e| e.user_message())?;
            Ok::<(Option<Profile>, Vec<Profile>, Vec<Screening>), String>((kel, profiles, screenings))
        }
    });

    rsx! {
        div { style: "margin-bottom:18px;",
            button {
                class: "glass-button",
                r#type: "button",
                onclick: move |_| nav.set(Screen::KelurahanBinaan),
                UiIcon { icon: Icon::ArrowLeft, size: 16 }
                span { "Kembali ke Kelurahan Binaan" }
            }
        }

        match data.cloned() {
            None => rsx! { Loading {} },
            Some(Err(message)) => rsx! { ErrorBox { message } },
            Some(Ok((None, _, _))) => rsx! {
                div { class: "glass-card empty", "Kelurahan tidak ditemukan." }
            },
            Some(Ok((Some(kel), profiles, screenings))) => {
                let kader_map: BTreeMap<Uuid, (String, String)> = profiles
                    .iter()
                    .map(|p| (p.id, (p.name.clone(), display_phone(&p.phone))))
                    .collect();

                let raw_name = kel.name.to_lowercase();
                let clean_name = raw_name
                    .trim_start_matches("kelurahan ")
                    .trim_start_matches("kel. ")
                    .trim()
                    .to_string();
                let org_kw = kel
                    .organization
                    .as_deref()
                    .map(|s| s.to_lowercase().trim_start_matches("kelurahan ").trim().to_string())
                    .unwrap_or_default();

                let q = search().trim().to_lowercase();
                let mut matched: Vec<Screening> = screenings
                    .into_iter()
                    .filter(|s| {
                        let k_field = s.patient_address_kelurahan.as_deref().unwrap_or("").to_lowercase();
                        let a_field = s.patient_address.to_lowercase();
                        let matches_area = (!clean_name.is_empty() && (k_field.contains(&clean_name) || a_field.contains(&clean_name)))
                            || (!org_kw.is_empty() && (k_field.contains(&org_kw) || a_field.contains(&org_kw)));
                        if !matches_area {
                            return false;
                        }
                        if q.is_empty() {
                            return true;
                        }
                        s.patient_name.to_lowercase().contains(&q)
                            || s.patient_nik.as_deref().unwrap_or("").to_lowercase().contains(&q)
                            || s.patient_address.to_lowercase().contains(&q)
                            || s.patient_address_rt.as_deref().unwrap_or("").to_lowercase().contains(&q)
                            || s.patient_address_rw.as_deref().unwrap_or("").to_lowercase().contains(&q)
                    })
                    .collect();

                matched.sort_by(|a, b| {
                    let ord = match sort_col() {
                        KelSort::Date => a.created_at.cmp(&b.created_at),
                        KelSort::Name => a.patient_name.to_lowercase().cmp(&b.patient_name.to_lowercase()),
                        KelSort::Address => a.patient_address.to_lowercase().cmp(&b.patient_address.to_lowercase()),
                    };
                    if sort_asc() { ord } else { ord.reverse() }
                });

                let total_rw = matched
                    .iter()
                    .filter_map(|s| s.patient_address_rw.as_deref().map(str::trim).filter(|v| !v.is_empty()))
                    .collect::<HashSet<_>>()
                    .len();
                let total_rt = matched
                    .iter()
                    .filter_map(|s| {
                        let rw = s.patient_address_rw.as_deref().map(str::trim).unwrap_or("");
                        let rt = s.patient_address_rt.as_deref().map(str::trim).unwrap_or("");
                        if rw.is_empty() && rt.is_empty() {
                            None
                        } else {
                            Some(format!("{rw}-{rt}"))
                        }
                    })
                    .collect::<HashSet<_>>()
                    .len();

                let mut rw_groups: BTreeMap<String, (usize, usize)> = BTreeMap::new();
                for s in matched.iter() {
                    let rw = s
                        .patient_address_rw
                        .as_deref()
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                        .unwrap_or("Tanpa RW")
                        .to_string();
                    let entry = rw_groups.entry(rw).or_insert((0, 0));
                    entry.0 += 1;
                    if is_suspect(s) {
                        entry.1 += 1;
                    }
                }

                let total = matched.len();
                let pages = total.div_ceil(PAGE_SIZE).max(1);
                let current = page().min(pages - 1);
                let start = current * PAGE_SIZE;
                let end = (start + PAGE_SIZE).min(total);

                let mut toggle_sort = move |target: KelSort| {
                    if sort_col() == target {
                        sort_asc.set(!sort_asc());
                    } else {
                        sort_col.set(target);
                        sort_asc.set(true);
                    }
                };

                rsx! {
                    div { class: "glass-card",
                        div { class: "card-head",
                            div {
                                h3 { class: "card-title", "{kel.name}" }
                                p { class: "card-sub", "Data skrining dengan alamat pasien di wilayah kelurahan ini." }
                            }
                            div { class: "search-wrap",
                                span { class: "search-icon", UiIcon { icon: Icon::Search, size: 16 } }
                                input {
                                    placeholder: "Cari nama, alamat, RT/RW…",
                                    value: "{search}",
                                    oninput: move |e| {
                                        search.set(e.value());
                                        page.set(0);
                                    },
                                }
                            }
                        }

                        div { class: "stat-mini-grid-3",
                            div { class: "mini-stat mini-glass",
                                p { class: "mini-stat-label", "Nama Kelurahan" }
                                h5 { class: "mini-stat-value", style: "font-size:17px;", "{kel.name}" }
                                span { class: "cell-sub", "{text_or_dash(kel.organization.as_deref())}" }
                            }
                            div { class: "mini-stat mini-glass",
                                p { class: "mini-stat-label", "Alamat Kelurahan" }
                                p { style: "margin:4px 0 0;font-size:13.5px;color:#374151;", "{text_or_dash(kel.address.as_deref())}" }
                            }
                            div { class: "mini-stat mini-green",
                                p { class: "mini-stat-label", "Total Skrining" }
                                h5 { class: "mini-stat-value", style: "color:#059669;", "{total}" }
                            }
                        }

                        div { class: "grid-2", style: "margin-bottom:20px;",
                            div { class: "mini-stat mini-blue",
                                p { class: "mini-stat-label", "Total RW" }
                                h5 { class: "mini-stat-value", "{total_rw}" }
                                span { class: "cell-sub", "Wilayah Rukun Warga" }
                            }
                            div { class: "mini-stat mini-amber",
                                p { class: "mini-stat-label", "Total RT" }
                                h5 { class: "mini-stat-value", "{total_rt}" }
                                span { class: "cell-sub", "Wilayah Rukun Tetangga" }
                            }
                        }

                        if !rw_groups.is_empty() {
                            div { class: "rw-chip-grid",
                                for (rw, (cnt, sus)) in rw_groups.iter() {
                                    div { class: "rw-chip",
                                        strong { "RW {rw}:" }
                                        span { "{cnt} skrining" }
                                        if *sus > 0 {
                                            span { class: "badge badge-danger", "{sus} suspek" }
                                        }
                                    }
                                }
                            }
                        }

                        if total == 0 {
                            div { class: "empty", "Belum ada skrining dengan alamat yang sesuai." }
                        } else {
                            div {
                                class: "table-scroll",
                                tabindex: 0,
                                role: "region",
                                "aria-label": "Tabel skrining kelurahan binaan",
                                table { class: "glass-table",
                                    thead {
                                        tr {
                                            th { "#" }
                                            th {
                                                button {
                                                    class: "sort-th-btn",
                                                    r#type: "button",
                                                    onclick: move |_| toggle_sort(KelSort::Name),
                                                    span { "Pasien" }
                                                    UiIcon { icon: Icon::Sort, size: 13 }
                                                }
                                            }
                                            th { "Kontak" }
                                            th { "Kader" }
                                            th {
                                                button {
                                                    class: "sort-th-btn",
                                                    r#type: "button",
                                                    onclick: move |_| toggle_sort(KelSort::Address),
                                                    span { "Alamat" }
                                                    UiIcon { icon: Icon::Sort, size: 13 }
                                                }
                                            }
                                            th {
                                                button {
                                                    class: "sort-th-btn",
                                                    r#type: "button",
                                                    onclick: move |_| toggle_sort(KelSort::Date),
                                                    span { "Tanggal" }
                                                    UiIcon { icon: Icon::Sort, size: 13 }
                                                }
                                            }
                                        }
                                    }
                                    tbody {
                                        for (idx, s) in matched[start..end].iter().enumerate() {
                                            {
                                                let sid = s.id;
                                                let (kname, kphone) = kader_map
                                                    .get(&s.kader_id)
                                                    .cloned()
                                                    .unwrap_or_else(|| ("-".into(), "-".into()));
                                                rsx! {
                                                    tr {
                                                        td { "{start + idx + 1}" }
                                                        td {
                                                            button {
                                                                class: "cell-link",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::Detail(sid)),
                                                                "{s.patient_name}"
                                                            }
                                                            div { class: "cell-sub", "NIK: {text_or_dash(s.patient_nik.as_deref())}" }
                                                        }
                                                        td { "{text_or_dash(s.patient_phone.as_deref())}" }
                                                        td {
                                                            div { style: "font-weight:600;", "{kname}" }
                                                            div { class: "cell-sub", "Hub: {kphone}" }
                                                        }
                                                        td {
                                                            div { "{text_or_dash(s.patient_address_domisili.as_deref().or(Some(s.patient_address.as_str())))}" }
                                                            div { class: "cell-sub",
                                                                "RT/RW {text_or_dash(s.patient_address_rt.as_deref())}/{text_or_dash(s.patient_address_rw.as_deref())} · {text_or_dash(s.patient_address_kelurahan.as_deref())}"
                                                            }
                                                        }
                                                        td { "{fmt_datetime_id(s.created_at)}" }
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
                                    " skrining"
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
}

// ====================================================== Puskesmas/Kelurahan: KaderDetail

#[component]
pub fn KaderDetail(kader_id: Uuid, nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let notice = ctx.notice;
    let my_profile = ctx.profile.cloned();
    let my_id = my_profile.as_ref().map(|p| p.id).unwrap_or_default();
    let my_role = my_profile.as_ref().map(|p| p.role).unwrap_or(Role::Kader);
    let my_supervisor_id = my_profile.as_ref().and_then(|p| p.supervisor_id);

    let mut refresh = use_signal(|| 0u32);
    let mut confirm_toggle = use_signal(|| false);
    let mut busy = use_signal(|| false);

    let data_client = ctx.client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let _ = refresh();
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            let kader = client
                .profile(&token, kader_id)
                .await
                .map_err(|e| e.user_message())?;
            let all_scrs = client
                .all_screenings(&token)
                .await
                .map_err(|e| e.user_message())?;
            let scrs: Vec<Screening> = all_scrs
                .into_iter()
                .filter(|s| s.kader_id == kader_id)
                .collect();
            Ok::<(Option<Profile>, Vec<Screening>), String>((kader, scrs))
        }
    });

    rsx! {
        div { style: "margin-bottom:18px;",
            button {
                class: "glass-button",
                r#type: "button",
                onclick: move |_| nav.set(Screen::Kaders),
                UiIcon { icon: Icon::ArrowLeft, size: 16 }
                span { "Kembali ke daftar kader" }
            }
        }

        match data.cloned() {
            None => rsx! { Loading {} },
            Some(Err(message)) => rsx! { ErrorBox { message } },
            Some(Ok((None, _))) => rsx! {
                div { class: "glass-card empty", "Data kader tidak ditemukan." }
            },
            Some(Ok((Some(kader), scrs))) => {
                let unique_patients = unique_patient_count(&scrs);
                let total_scrs = scrs.len();
                let suspect_count = scrs.iter().filter(|s| is_suspect(s)).count();

                let toggle_client = ctx.client.clone();
                let toggle_token = token.clone();
                let current_active = kader.is_active;
                let existing_sup = kader.supervisor_id;
                let do_toggle = move |_| {
                    if busy() {
                        return;
                    }
                    busy.set(true);
                    let sync_sup = if !current_active && existing_sup.is_none() {
                        match my_role {
                            Role::Puskesmas => Some(my_id),
                            Role::Kelurahan => my_supervisor_id,
                            _ => None,
                        }
                    } else {
                        None
                    };
                    let client = toggle_client.clone();
                    let token = toggle_token.clone();
                    let mut notice = notice;
                    spawn(async move {
                        match client.set_kader_active(&token, kader_id, !current_active, sync_sup).await {
                            Ok(updated) => {
                                notice.set(Some(format!(
                                    "Status kader {} diperbarui menjadi {}.",
                                    updated.name,
                                    if updated.is_active { "Aktif" } else { "Tidak Aktif" }
                                )));
                                confirm_toggle.set(false);
                                refresh.set(refresh() + 1);
                            }
                            Err(err) => {
                                notice.set(Some(err.user_message()));
                                confirm_toggle.set(false);
                            }
                        }
                        busy.set(false);
                    });
                };

                rsx! {
                    div { class: "form-grid", style: "margin-bottom:20px;",
                        div { class: "span-8",
                            div { class: "glass-card", style: "height:100%;",
                                div { class: "card-head",
                                    div {
                                        h3 { class: "card-title", "{kader.name}" }
                                        p { class: "card-sub", "Detail kader mitra di wilayah kerja Anda." }
                                    }
                                    if kader.is_active {
                                        span { class: "badge badge-ok", "Aktif" }
                                    } else {
                                        span { class: "badge badge-warn", "Tidak Aktif" }
                                    }
                                }
                                div { class: "grid-2",
                                    div {
                                        p { class: "info-label", "Nomor HP" }
                                        p { class: "info-value", "{display_phone(&kader.phone)}" }
                                    }
                                    div {
                                        p { class: "info-label", "Organisasi / Instansi" }
                                        p { class: "info-value", "{text_or_dash(kader.organization.as_deref())}" }
                                    }
                                    div {
                                        p { class: "info-label", "Wilayah" }
                                        p { class: "info-value", {kader.area().unwrap_or_else(|| "-".to_string())} }
                                    }
                                    div {
                                        p { class: "info-label", "Terdaftar sejak" }
                                        p { class: "info-value", "{fmt_datetime_id(kader.created_at)}" }
                                    }
                                    div { style: "grid-column:span 2;",
                                        p { class: "info-label", "Catatan" }
                                        p { style: "margin:0;color:#4b5563;", "{text_or_dash(kader.notes.as_deref())}" }
                                    }
                                }
                            }
                        }

                        div { class: "span-4",
                            div { class: "glass-card", style: "height:100%;display:flex;flex-direction:column;justify-content:space-between;",
                                div {
                                    h4 { class: "card-title", style: "margin-bottom:8px;", "Kelola Status" }
                                    p { class: "card-sub", "Aktif/nonaktifkan akses kader ini ke aplikasi." }
                                }
                                if confirm_toggle() {
                                    div { class: "alert alert-warn", style: "flex-direction:column;margin-top:16px;margin-bottom:0;",
                                        span { "Ubah status aktif kader ini?" }
                                        div { class: "toolbar",
                                            button {
                                                class: "btn btn-sm btn-primary",
                                                r#type: "button",
                                                disabled: busy(),
                                                onclick: do_toggle,
                                                "Ya, ubah"
                                            }
                                            button {
                                                class: "btn btn-sm",
                                                r#type: "button",
                                                onclick: move |_| confirm_toggle.set(false),
                                                "Batal"
                                            }
                                        }
                                    }
                                } else {
                                    button {
                                        class: if kader.is_active { "btn btn-danger" } else { "glass-button" },
                                        style: "width:100%;margin-top:20px;padding:12px;",
                                        r#type: "button",
                                        onclick: move |_| confirm_toggle.set(true),
                                        if kader.is_active { "Nonaktifkan Kader" } else { "Aktifkan Kader" }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "stat-mini-grid-3",
                        div { class: "mini-stat mini-blue",
                            p { class: "mini-stat-label", "Pasien Unik" }
                            h5 { class: "mini-stat-value", "{unique_patients}" }
                        }
                        div { class: "mini-stat mini-green",
                            p { class: "mini-stat-label", "Total Skrining" }
                            h5 { class: "mini-stat-value", "{total_scrs}" }
                        }
                        div { class: "mini-stat mini-amber",
                            p { class: "mini-stat-label", "Suspek TBC" }
                            h5 { class: "mini-stat-value", style: "color:#dc2626;", "{suspect_count}" }
                        }
                    }

                    div { class: "glass-card",
                        div { class: "card-head",
                            div {
                                h4 { class: "card-title", "Skrining yang Dicatat" }
                                p { class: "card-sub", "Daftar skrining yang diinput oleh kader ini." }
                            }
                            span { class: "badge badge-info", "{total_scrs} total" }
                        }
                        if scrs.is_empty() {
                            div { class: "empty", "Belum ada skrining tercatat." }
                        } else {
                            div {
                                class: "table-scroll",
                                tabindex: 0,
                                role: "region",
                                "aria-label": "Tabel skrining oleh kader",
                                table { class: "glass-table",
                                    thead {
                                        tr {
                                            th { "No" }
                                            th { "Pasien" }
                                            th { "NIK" }
                                            th { "Alamat" }
                                            th { "Tanggal" }
                                            th { "Status" }
                                        }
                                    }
                                    tbody {
                                        for (idx, s) in scrs.iter().enumerate() {
                                            {
                                                let sid = s.id;
                                                rsx! {
                                                    tr {
                                                        td { "{idx + 1}" }
                                                        td {
                                                            button {
                                                                class: "cell-link",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::Detail(sid)),
                                                                "{s.patient_name}"
                                                            }
                                                        }
                                                        td { "{text_or_dash(s.patient_nik.as_deref())}" }
                                                        td { "{text_or_dash(s.patient_address_domisili.as_deref().or(Some(s.patient_address.as_str())))}" }
                                                        td { "{fmt_datetime_id(s.created_at)}" }
                                                        td { StatusBadge { suspect: is_suspect(s) } }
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
            }
        }
    }
}

// ====================================================== Pemda: UserDetail

#[component]
pub fn UserDetail(user_id: Uuid, nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let notice = ctx.notice;

    let mut refresh = use_signal(|| 0u32);
    let mut name = use_signal(String::new);
    let mut nik = use_signal(String::new);
    let mut is_active = use_signal(|| false);
    let mut organization = use_signal(String::new);
    let mut address = use_signal(String::new);
    let mut rt_code = use_signal(String::new);
    let mut rw_code = use_signal(String::new);
    let mut supervisor_id = use_signal(String::new);
    let mut kelurahan_user_id = use_signal(String::new);
    let mut notes = use_signal(String::new);
    let mut initialized = use_signal(|| false);
    let mut saving = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let data_client = ctx.client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let _ = refresh();
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            let user = client
                .profile(&token, user_id)
                .await
                .map_err(|e| e.user_message())?;
            let all = client
                .managed_profiles(&token)
                .await
                .map_err(|e| e.user_message())?;
            if let Some(ref u) = user {
                if !initialized() {
                    name.set(u.name.clone());
                    nik.set(u.nik.clone().unwrap_or_default());
                    is_active.set(u.is_active);
                    organization.set(u.organization.clone().unwrap_or_default());
                    address.set(u.address.clone().unwrap_or_default());
                    rt_code.set(u.rt_code.clone().unwrap_or_default());
                    rw_code.set(u.rw_code.clone().unwrap_or_default());
                    supervisor_id.set(u.supervisor_id.map(|id| id.to_string()).unwrap_or_default());
                    kelurahan_user_id.set(u.kelurahan_user_id.map(|id| id.to_string()).unwrap_or_default());
                    notes.set(u.notes.clone().unwrap_or_default());
                    initialized.set(true);
                }
            }
            Ok::<(Option<Profile>, Vec<Profile>), String>((user, all))
        }
    });

    rsx! {
        div { style: "margin-bottom:18px;",
            button {
                class: "glass-button",
                r#type: "button",
                onclick: move |_| nav.set(Screen::Users),
                UiIcon { icon: Icon::ArrowLeft, size: 16 }
                span { "Kembali" }
            }
        }

        match data.cloned() {
            None => rsx! { Loading {} },
            Some(Err(message)) => rsx! { ErrorBox { message } },
            Some(Ok((None, _))) => rsx! {
                div { class: "glass-card empty", "Pengguna tidak ditemukan." }
            },
            Some(Ok((Some(user), all_profiles))) => {
                let puskesmas_opts: Vec<Profile> = all_profiles
                    .iter()
                    .filter(|p| p.role == Role::Puskesmas && p.is_active)
                    .cloned()
                    .collect();
                let kelurahan_opts: Vec<Profile> = all_profiles
                    .iter()
                    .filter(|p| p.role == Role::Kelurahan && p.is_active)
                    .cloned()
                    .collect();

                let sup_name = user
                    .supervisor_id
                    .and_then(|sid| all_profiles.iter().find(|p| p.id == sid).map(|p| p.name.clone()));

                let save_client = ctx.client.clone();
                let save_token = token.clone();
                let on_save = move |evt: FormEvent| {
                    evt.prevent_default();
                    if saving() {
                        return;
                    }
                    error.set(None);
                    if name().trim().len() < 2 {
                        error.set(Some("Nama lengkap wajib diisi.".into()));
                        return;
                    }
                    saving.set(true);
                    let sup_uuid = Uuid::parse_str(supervisor_id().trim()).ok();
                    let kel_uuid = Uuid::parse_str(kelurahan_user_id().trim()).ok();
                    let patch = json!({
                        "name": name().trim(),
                        "nik": opt_str(&nik()),
                        "is_active": is_active(),
                        "organization": opt_str(&organization()),
                        "address": opt_str(&address()),
                        "rt_code": opt_str(&rt_code()),
                        "rw_code": opt_str(&rw_code()),
                        "supervisor_id": sup_uuid,
                        "kelurahan_user_id": kel_uuid,
                        "notes": opt_str(&notes()),
                    });
                    let client = save_client.clone();
                    let token = save_token.clone();
                    let mut notice = notice;
                    spawn(async move {
                        match client.update_profile(&token, user_id, &patch).await {
                            Ok(_) => {
                                notice.set(Some("Data pengguna berhasil diperbarui.".into()));
                                refresh.set(refresh() + 1);
                            }
                            Err(err) => error.set(Some(err.user_message())),
                        }
                        saving.set(false);
                    });
                };

                rsx! {
                    div { class: "form-grid",
                        div { class: "span-8",
                            div { class: "glass-card",
                                div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                                    div { class: "stat-icon-box", UiIcon { icon: Icon::UserSettings, size: 22 } }
                                    div {
                                        h3 { class: "card-title", "Informasi Pengguna" }
                                        p { class: "card-sub", "Kelola identitas, wilayah, dan status pengguna." }
                                    }
                                }

                                if let Some(msg) = error() {
                                    div { class: "alert alert-error",
                                        UiIcon { icon: Icon::Alert, size: 17 }
                                        span { "{msg}" }
                                    }
                                }

                                form { onsubmit: on_save,
                                    div { class: "form-grid",
                                        div { class: "field span-12",
                                            label { "Nama Lengkap" }
                                            input {
                                                value: "{name}",
                                                oninput: move |e| name.set(e.value()),
                                            }
                                        }
                                        div { class: "field span-6",
                                            label { "NIK" }
                                            input {
                                                placeholder: "NIK 16 digit",
                                                value: "{nik}",
                                                oninput: move |e| nik.set(e.value()),
                                            }
                                        }
                                        div { class: "field span-6",
                                            label { "Peran" }
                                            input { readonly: true, value: "{user.role.label()}" }
                                        }
                                        div { class: "field span-12",
                                            label { "Status Akun" }
                                            label { class: "checkline",
                                                input {
                                                    r#type: "checkbox",
                                                    checked: is_active(),
                                                    onchange: move |e| is_active.set(e.checked()),
                                                }
                                                span { "Aktifkan pengguna ini" }
                                            }
                                        }
                                        div { class: "field span-12",
                                            label { "Instansi / Organisasi" }
                                            input {
                                                value: "{organization}",
                                                oninput: move |e| organization.set(e.value()),
                                            }
                                        }
                                        div { class: "field span-12",
                                            label { "Alamat Domisili" }
                                            input {
                                                value: "{address}",
                                                oninput: move |e| address.set(e.value()),
                                            }
                                        }
                                        div { class: "field span-6",
                                            label { "RT" }
                                            input {
                                                maxlength: "3",
                                                placeholder: "001",
                                                value: "{rt_code}",
                                                oninput: move |e| rt_code.set(e.value()),
                                            }
                                        }
                                        div { class: "field span-6",
                                            label { "RW" }
                                            input {
                                                maxlength: "3",
                                                placeholder: "001",
                                                value: "{rw_code}",
                                                oninput: move |e| rw_code.set(e.value()),
                                            }
                                        }
                                        if matches!(user.role, Role::Kader | Role::Kelurahan) {
                                            div { class: "field span-6",
                                                label { "Puskesmas Pembina" }
                                                select {
                                                    value: "{supervisor_id}",
                                                    onchange: move |e| supervisor_id.set(e.value()),
                                                    option { value: "", "Tidak ada" }
                                                    for p in puskesmas_opts.iter() {
                                                        option {
                                                            value: "{p.id}",
                                                            selected: p.id.to_string() == supervisor_id(),
                                                            "{p.name}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if user.role == Role::Kader {
                                            div { class: "field span-6",
                                                label { "Kelurahan" }
                                                {
                                                    let kel_opts_change = kelurahan_opts.clone();
                                                    rsx! {
                                                        select {
                                                            value: "{kelurahan_user_id}",
                                                            onchange: move |e| {
                                                                let val = e.value();
                                                                kelurahan_user_id.set(val.clone());
                                                                if let Ok(kid) = Uuid::parse_str(val.trim()) {
                                                                    if let Some(kel) = kel_opts_change.iter().find(|k| k.id == kid) {
                                                                        supervisor_id.set(
                                                                            kel.supervisor_id
                                                                                .map(|id| id.to_string())
                                                                                .unwrap_or_default(),
                                                                        );
                                                                    }
                                                                }
                                                            },
                                                            option { value: "", "Tidak ada" }
                                                            for k in kelurahan_opts.iter() {
                                                                option {
                                                                    value: "{k.id}",
                                                                    selected: k.id.to_string() == kelurahan_user_id(),
                                                                    "{k.name}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        div { class: "field span-12",
                                            label { "Catatan" }
                                            textarea {
                                                value: "{notes}",
                                                oninput: move |e| notes.set(e.value()),
                                            }
                                        }
                                    }

                                    div { class: "toolbar", style: "justify-content:flex-end;margin-top:18px;",
                                        button {
                                            class: "glass-button",
                                            r#type: "submit",
                                            disabled: saving(),
                                            UiIcon { icon: Icon::Save, size: 16 }
                                            span { if saving() { "Menyimpan…" } else { "Simpan Perubahan" } }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "span-4",
                            div { class: "glass-card",
                                div { class: "card-head",
                                    h4 { class: "card-title", "Ringkasan" }
                                    if user.is_active {
                                        span { class: "badge badge-ok", "Aktif" }
                                    } else {
                                        span { class: "badge badge-warn", "Tidak Aktif" }
                                    }
                                }
                                div { style: "display:flex;flex-direction:column;gap:12px;font-size:13.5px;",
                                    div { style: "display:flex;justify-content:space-between;border-bottom:1px solid #f3f4f6;padding-bottom:8px;",
                                        span { class: "hint", "Nama" }
                                        strong { "{user.name}" }
                                    }
                                    div { style: "display:flex;justify-content:space-between;border-bottom:1px solid #f3f4f6;padding-bottom:8px;",
                                        span { class: "hint", "Nomor HP" }
                                        strong { "{display_phone(&user.phone)}" }
                                    }
                                    div { style: "display:flex;justify-content:space-between;border-bottom:1px solid #f3f4f6;padding-bottom:8px;",
                                        span { class: "hint", "Peran" }
                                        strong { "{user.role.label()}" }
                                    }
                                    div { style: "display:flex;justify-content:space-between;border-bottom:1px solid #f3f4f6;padding-bottom:8px;",
                                        span { class: "hint", "Dibuat" }
                                        strong { "{fmt_date_short_id(user.created_at)}" }
                                    }
                                    div { style: "display:flex;justify-content:space-between;border-bottom:1px solid #f3f4f6;padding-bottom:8px;",
                                        span { class: "hint", "Instansi" }
                                        strong { "{text_or_dash(user.organization.as_deref())}" }
                                    }
                                    if matches!(user.role, Role::Kader | Role::Kelurahan) {
                                        div { style: "display:flex;justify-content:space-between;",
                                            span { class: "hint", "Puskesmas Pembina" }
                                            strong { {sup_name.unwrap_or_else(|| "-".into())} }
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
}

fn opt_str(val: &str) -> Option<String> {
    let t = val.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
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
