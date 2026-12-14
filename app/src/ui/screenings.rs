use chrono::{Datelike, NaiveDate, Utc};
use dioxus::prelude::*;
use situba_core::client::google_maps_url;
use situba_core::models::{title_case, Answers};
use situba_core::screening::{self, RISK_QUESTIONS, SYMPTOM_QUESTIONS};
use situba_core::{Role, Screening, ScreeningInput, BUCKET_SCREENING_PHOTOS, PAGE_SIZE};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{
    fmt_date_id, fmt_date_short_id, fmt_datetime_id, fmt_time_wib, number_or_dash, open_url,
    pick_file, request_gps_location, sanitize_filename, save_export, text_or_dash, ErrorBox,
    Loading, PickedFile, StatusBadge,
};
use crate::ui::icons::{Icon, UiIcon};
use crate::ui::shell::Screen;

const MAX_SCREENING_PHOTO_BYTES: usize = 10 * 1024 * 1024;

// ============================================================== list

#[component]
pub fn ScreeningList(nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let client = ctx.client.clone();
    let token = ctx.token().unwrap_or_default();
    let notice = ctx.notice;
    let my_profile = ctx.profile.cloned();
    let my_role = my_profile.as_ref().map(|p| p.role).unwrap_or(Role::Kader);
    let can_create = my_role == Role::Kader;
    let can_modify = matches!(my_role, Role::Kader | Role::Pemda);

    let mut query = use_signal(String::new);
    let mut date_from = use_signal(String::new);
    let mut date_to = use_signal(String::new);
    let mut page = use_signal(|| 0usize);
    let mut refresh = use_signal(|| 0u32);
    let mut pending_delete = use_signal(|| None::<Uuid>);
    let mut exporting = use_signal(|| false);

    let data_client = client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let _ = refresh();
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            let rows = client
                .all_screenings(&token)
                .await
                .map_err(|e| e.user_message())?;
            let mut kader_names = BTreeMap::new();
            if my_role != Role::Kader {
                if let Ok(profiles) = client.managed_profiles(&token).await {
                    for p in profiles {
                        kader_names.insert(p.id, p.name);
                    }
                }
            }
            Ok::<(Vec<Screening>, BTreeMap<Uuid, String>), String>((rows, kader_names))
        }
    });

    let rows_opt = data.cloned();
    let (all_rows, kader_names): (Vec<Screening>, BTreeMap<Uuid, String>) = rows_opt
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .cloned()
        .unwrap_or_default();

    let from_parsed = NaiveDate::parse_from_str(date_from().trim(), "%Y-%m-%d").ok();
    let to_parsed = NaiveDate::parse_from_str(date_to().trim(), "%Y-%m-%d").ok();

    let filtered: Vec<Screening> = all_rows
        .iter()
        .filter(|s| matches_query(s, &query(), from_parsed, to_parsed))
        .cloned()
        .collect();
    let total = filtered.len();
    let pages = total.div_ceil(PAGE_SIZE).max(1);
    let current = page().min(pages - 1);
    let start = current * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(total);

    let distinct_rt = filtered
        .iter()
        .filter_map(|s| s.patient_address_rt.as_deref().map(str::trim).filter(|v| !v.is_empty()))
        .collect::<HashSet<_>>()
        .len();
    let distinct_rw = filtered
        .iter()
        .filter_map(|s| s.patient_address_rw.as_deref().map(str::trim).filter(|v| !v.is_empty()))
        .collect::<HashSet<_>>()
        .len();
    let distinct_kel = filtered
        .iter()
        .filter_map(|s| s.patient_address_kelurahan.as_deref().map(str::trim).filter(|v| !v.is_empty()))
        .collect::<HashSet<_>>()
        .len();

    let fallback_kader = my_profile.map(|p| p.name).unwrap_or_default();
    let export_rows = filtered.clone();
    let export_kaders = kader_names.clone();
    let export_filename = format!(
        "skrining-{}-{}.xlsx",
        my_role.as_str(),
        chrono::Local::now().format("%Y%m%d-%H%M")
    );
    let do_export = move |_| {
        if exporting() {
            return;
        }
        exporting.set(true);
        let rows = export_rows.clone();
        let name = fallback_kader.clone();
        let kaders = export_kaders.clone();
        let filename = export_filename.clone();
        spawn(async move {
            let mut notice = notice;
            match situba_core::export::export_workbook_with_kaders(&name, &rows, &kaders) {
                Ok(bytes) => match save_export(&filename, &bytes) {
                    Ok(path) => notice.set(Some(format!("Ekspor tersimpan: {path}"))),
                    Err(error) if error == "Penyimpanan dibatalkan." => {}
                    Err(error) => notice.set(Some(format!("Gagal menyimpan ekspor: {error}"))),
                },
                Err(error) => notice.set(Some(error.user_message())),
            }
            exporting.set(false);
        });
    };

    let confirm_delete = move |_| {
        let Some(id) = pending_delete() else { return };
        let client = client.clone();
        let token = token.clone();
        spawn(async move {
            let mut notice = notice;
            match client.delete_screening(&token, id).await {
                Ok(()) => {
                    notice.set(Some("Skrining pasien telah dihapus.".into()));
                    pending_delete.set(None);
                    refresh.set(refresh() + 1);
                }
                Err(error) => {
                    notice.set(Some(error.user_message()));
                    pending_delete.set(None);
                }
            }
        });
    };

    let (heading, subheading) = match my_role {
        Role::Kader => (
            "Daftar Skrining Pasien",
            "Kelola laporan skrining yang Anda catat di lapangan.",
        ),
        Role::Puskesmas => (
            "Monitoring Skrining Pasien",
            "Pantau laporan skrining yang dicatat kader mitra puskesmas.",
        ),
        Role::Kelurahan => (
            "Monitoring Skrining Wilayah",
            "Pantau laporan skrining di wilayah kelurahan Anda.",
        ),
        Role::Pemda => (
            "Data Skrining Kader",
            "Rekap seluruh skrining yang diinput oleh kader.",
        ),
    };

    rsx! {
        div { class: "glass-card",
            div { class: "card-head",
                div {
                    h3 { class: "card-title", "{heading}" }
                    p { class: "card-sub", "{subheading} ({total} catatan)" }
                }
                div { class: "toolbar",
                    if can_create {
                        button {
                            class: "glass-button-cta",
                            r#type: "button",
                            onclick: move |_| nav.set(Screen::NewScreening),
                            UiIcon { icon: Icon::AddCircle, size: 17 }
                            span { "Tambah Skrining" }
                        }
                    }
                    button {
                        class: "glass-button",
                        r#type: "button",
                        onclick: do_export,
                        disabled: exporting() || filtered.is_empty(),
                        UiIcon { icon: Icon::FileExcel, size: 17 }
                        span { if exporting() { "Menyiapkan…" } else { "Export Excel" } }
                    }
                    div { class: "search-wrap",
                        span { class: "search-icon", UiIcon { icon: Icon::Search, size: 16 } }
                        input {
                            placeholder: "Cari nama, NIK, HP, RT/RW, kelurahan…",
                            value: "{query}",
                            oninput: move |e| {
                                query.set(e.value());
                                page.set(0);
                            },
                        }
                    }
                    input {
                        class: "date-filter-input",
                        r#type: "date",
                        title: "Dari tanggal",
                        value: "{date_from}",
                        onchange: move |e| {
                            date_from.set(e.value());
                            page.set(0);
                        },
                    }
                    input {
                        class: "date-filter-input",
                        r#type: "date",
                        title: "Sampai tanggal",
                        value: "{date_to}",
                        onchange: move |e| {
                            date_to.set(e.value());
                            page.set(0);
                        },
                    }
                }
            }

            if my_role == Role::Pemda {
                div { class: "stat-mini-grid-4",
                    div { class: "mini-stat mini-blue",
                        p { class: "mini-stat-label", "Jumlah Skrining" }
                        h5 { class: "mini-stat-value", "{total}" }
                    }
                    div { class: "mini-stat mini-green",
                        p { class: "mini-stat-label", "Jumlah RT" }
                        h5 { class: "mini-stat-value", "{distinct_rt}" }
                    }
                    div { class: "mini-stat mini-amber",
                        p { class: "mini-stat-label", "Jumlah RW" }
                        h5 { class: "mini-stat-value", "{distinct_rw}" }
                    }
                    div { class: "mini-stat mini-purple",
                        p { class: "mini-stat-label", "Jumlah Kelurahan" }
                        h5 { class: "mini-stat-value", "{distinct_kel}" }
                    }
                }
            }

            if pending_delete().is_some() {
                div { class: "alert alert-error",
                    style: "justify-content:space-between;align-items:center;flex-wrap:wrap;",
                    div { style: "display:flex;align-items:center;gap:8px;",
                        UiIcon { icon: Icon::Alert, size: 18 }
                        span { "Hapus skrining ini? Tindakan tidak dapat dibatalkan." }
                    }
                    div { class: "toolbar",
                        button { class: "btn btn-sm btn-danger", r#type: "button", onclick: confirm_delete, "Ya, hapus" }
                        button {
                            class: "btn btn-sm",
                            r#type: "button",
                            onclick: move |_| pending_delete.set(None),
                            "Batal"
                        }
                    }
                }
            }

            match rows_opt {
                None => rsx! { Loading {} },
                Some(Err(message)) => rsx! { ErrorBox { message } },
                Some(Ok(_)) => rsx! {
                    if total == 0 {
                        div { class: "empty",
                            div { class: "empty-icon", UiIcon { icon: Icon::Stethoscope, size: 24 } }
                            if query().is_empty() && from_parsed.is_none() && to_parsed.is_none() {
                                "Belum ada skrining tercatat."
                            } else {
                                "Tidak ada catatan yang cocok dengan filter."
                            }
                        }
                    } else {
                        div {
                            class: "table-scroll desktop-only-table",
                            tabindex: 0,
                            role: "region",
                            "aria-label": "Tabel data skrining pasien",
                            table { class: "glass-table",
                                thead {
                                    tr {
                                        th { style: "text-align:center;width:54px;", "No." }
                                        th { "Pasien" }
                                        th { "Wilayah" }
                                        if my_role != Role::Kader {
                                            th { "Kader" }
                                        }
                                        th { style: "text-align:center;", "Gejala" }
                                        th { "Status" }
                                        th { "Waktu" }
                                        th { style: "text-align:right;", "Aksi" }
                                    }
                                }
                                tbody {
                                    for (idx, s) in filtered[start..end].iter().enumerate() {
                                        {
                                            let row_no = start + idx + 1;
                                            let id = s.id;
                                            let pos = screening::symptom_count(&s.answers);
                                            rsx! {
                                                tr {
                                                    td { style: "text-align:center;font-weight:700;color:#6b7280;", "{row_no}" }
                                                    td {
                                                        button {
                                                            class: "cell-link",
                                                            r#type: "button",
                                                            onclick: move |_| nav.set(Screen::Detail(id)),
                                                            "{s.patient_name}"
                                                        }
                                                        div { class: "cell-sub",
                                                            "NIK {text_or_dash(s.patient_nik.as_deref())}"
                                                            " · {text_or_dash(s.patient_gender.as_deref())}"
                                                            " · "
                                                            {s.patient_age.map(|a| a.to_string()).unwrap_or_else(|| "-".to_string())}
                                                            " th"
                                                        }
                                                    }
                                                    td {
                                                        div { class: "cell-main", style: "font-weight:600;", "{text_or_dash(s.patient_address_kelurahan.as_deref())}" }
                                                        div { class: "cell-sub",
                                                            "RT {text_or_dash(s.patient_address_rt.as_deref())}"
                                                            " / RW {text_or_dash(s.patient_address_rw.as_deref())}"
                                                        }
                                                    }
                                                    if my_role != Role::Kader {
                                                        td {
                                                            div { style: "font-weight:600;color:#374151;",
                                                                {kader_names.get(&s.kader_id).cloned().unwrap_or_else(|| "-".to_string())}
                                                            }
                                                        }
                                                    }
                                                    td { style: "text-align:center;",
                                                        span {
                                                            class: if pos > 0 { "count-pill count-pill-red" } else { "count-pill count-pill-green" },
                                                            "{pos}"
                                                        }
                                                    }
                                                    td { StatusBadge { suspect: screening::is_suspect(s) } }
                                                    td {
                                                        div { style: "font-weight:600;color:#374151;", "{fmt_date_short_id(s.created_at)}" }
                                                        div { class: "cell-sub", "{fmt_time_wib(s.created_at)}" }
                                                    }
                                                    td {
                                                        div { class: "row-actions",
                                                            button {
                                                                class: "btn btn-sm",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::Detail(id)),
                                                                "Detail"
                                                                UiIcon { icon: Icon::ArrowRight, size: 13 }
                                                            }
                                                            if can_modify {
                                                                button {
                                                                    class: "btn btn-sm btn-outline-blue",
                                                                    r#type: "button",
                                                                    onclick: move |_| nav.set(Screen::Edit(id)),
                                                                    UiIcon { icon: Icon::Edit, size: 13 }
                                                                    "Edit"
                                                                }
                                                                button {
                                                                    class: "btn btn-sm btn-danger",
                                                                    r#type: "button",
                                                                    onclick: move |_| pending_delete.set(Some(id)),
                                                                    UiIcon { icon: Icon::Trash, size: 13 }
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
                            for (idx, s) in filtered[start..end].iter().enumerate() {
                                {
                                    let row_no = start + idx + 1;
                                    let id = s.id;
                                    let pos = screening::symptom_count(&s.answers);
                                    let age_label = s.patient_age.map(|a| a.to_string()).unwrap_or_else(|| "-".to_string());
                                    rsx! {
                                        div { key: "m-scr-{id}", class: "mobile-card",
                                            div { class: "mobile-card-top",
                                                div { style: "min-width:0;",
                                                    button {
                                                        class: "cell-link",
                                                        r#type: "button",
                                                        onclick: move |_| nav.set(Screen::Detail(id)),
                                                        "#{row_no} · {s.patient_name}"
                                                    }
                                                    div { class: "cell-sub",
                                                        "NIK {text_or_dash(s.patient_nik.as_deref())} · {text_or_dash(s.patient_gender.as_deref())} · {age_label} th"
                                                    }
                                                }
                                                StatusBadge { suspect: screening::is_suspect(s) }
                                            }
                                            div { class: "mobile-card-meta",
                                                span {
                                                    "{text_or_dash(s.patient_address_kelurahan.as_deref())} · RT {text_or_dash(s.patient_address_rt.as_deref())} / RW {text_or_dash(s.patient_address_rw.as_deref())}"
                                                }
                                                if my_role != Role::Kader {
                                                    span {
                                                        "Kader: {kader_names.get(&s.kader_id).cloned().unwrap_or_else(|| \"-\".to_string())}"
                                                    }
                                                }
                                            }
                                            div { class: "mobile-card-foot",
                                                div { style: "display:flex;align-items:center;gap:8px;",
                                                    span {
                                                        class: if pos > 0 { "count-pill count-pill-red" } else { "count-pill count-pill-green" },
                                                        "{pos} gejala"
                                                    }
                                                    span { class: "cell-sub", "{fmt_date_short_id(s.created_at)} · {fmt_time_wib(s.created_at)}" }
                                                }
                                                div { class: "row-actions",
                                                    button {
                                                        class: "btn btn-sm",
                                                        r#type: "button",
                                                        onclick: move |_| nav.set(Screen::Detail(id)),
                                                        "Detail"
                                                    }
                                                    if can_modify {
                                                        button {
                                                            class: "btn btn-sm btn-outline-blue",
                                                            r#type: "button",
                                                            onclick: move |_| nav.set(Screen::Edit(id)),
                                                            UiIcon { icon: Icon::Edit, size: 13 }
                                                            span { "Edit" }
                                                        }
                                                        button {
                                                            class: "btn btn-sm btn-danger",
                                                            r#type: "button",
                                                            onclick: move |_| pending_delete.set(Some(id)),
                                                            UiIcon { icon: Icon::Trash, size: 13 }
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
                },
            }
        }
    }
}

fn matches_query(
    s: &Screening,
    query: &str,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
) -> bool {
    if from.is_some() || to.is_some() {
        let Some(created) = s.created_at.map(|d| d.date_naive()) else {
            return false;
        };
        if let Some(f) = from {
            if created < f {
                return false;
            }
        }
        if let Some(t) = to {
            if created > t {
                return false;
            }
        }
    }
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let haystack = [
        s.patient_name.as_str(),
        s.patient_nik.as_deref().unwrap_or(""),
        s.patient_phone.as_deref().unwrap_or(""),
        s.patient_address_kelurahan.as_deref().unwrap_or(""),
        s.patient_address_rt.as_deref().unwrap_or(""),
        s.patient_address_rw.as_deref().unwrap_or(""),
    ];
    haystack
        .iter()
        .any(|value| value.to_lowercase().contains(&q))
}

// ============================================================== detail

#[component]
pub fn ScreeningDetail(id: Uuid, nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let client = ctx.client.clone();
    let token = ctx.token().unwrap_or_default();
    let notice = ctx.notice;
    let my_role = ctx.profile.cloned().map(|p| p.role).unwrap_or(Role::Kader);
    let can_modify = matches!(my_role, Role::Kader | Role::Pemda);
    let mut confirm_del = use_signal(|| false);

    let data_client = client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            let screening = client
                .screening(&token, id)
                .await
                .map_err(|e| e.user_message())?;
            let signed_url = match screening.as_ref().and_then(|s| s.photo_path.as_deref()) {
                Some(path) if !path.trim().is_empty() => client
                    .create_signed_url(&token, BUCKET_SCREENING_PHOTOS, path, 3600)
                    .await
                    .ok(),
                _ => None,
            };
            Ok::<(Option<Screening>, Option<String>), String>((screening, signed_url))
        }
    });

    let delete_client = client.clone();
    let delete_token = token.clone();
    let delete_with_photo = move |photo_path: Option<String>| {
        let client = delete_client.clone();
        let token = delete_token.clone();
        spawn(async move {
            let mut notice = notice;
            match client.delete_screening(&token, id).await {
                Ok(()) => {
                    if let Some(path) = photo_path.filter(|p| !p.trim().is_empty()) {
                        let _ = client
                            .delete_object(&token, BUCKET_SCREENING_PHOTOS, &path)
                            .await;
                    }
                    notice.set(Some("Skrining pasien telah dihapus.".into()));
                    nav.set(Screen::Screenings);
                }
                Err(error) => notice.set(Some(error.user_message())),
            }
        });
    };

    rsx! {
        div { style: "margin-bottom:18px;",
            button {
                class: "glass-button",
                r#type: "button",
                onclick: move |_| nav.set(Screen::Screenings),
                UiIcon { icon: Icon::ArrowLeft, size: 16 }
                span { "Kembali" }
            }
        }

        match data.cloned() {
            None => rsx! { Loading {} },
            Some(Err(message)) => rsx! { ErrorBox { message } },
            Some(Ok((None, _))) => rsx! {
                div { class: "glass-card empty",
                    p { "Skrining tidak ditemukan." }
                    button { class: "btn", r#type: "button", onclick: move |_| nav.set(Screen::Screenings), "Kembali" }
                }
            },
            Some(Ok((Some(s), signed_photo_url))) => {
                let photo_for_delete = s.photo_path.clone();
                let mut notice_sig = notice;
                rsx! {
                    div { class: "glass-card",
                        div { class: "card-head",
                            div {
                                h3 { class: "card-title", "Detail Skrining Pasien" }
                                p { class: "card-sub", "Lihat detail skrining yang tercatat." }
                            }
                            div { class: "toolbar",
                                if can_modify {
                                    button {
                                        class: "btn btn-outline-blue",
                                        r#type: "button",
                                        onclick: {
                                            let id = s.id;
                                            move |_| nav.set(Screen::Edit(id))
                                        },
                                        UiIcon { icon: Icon::Edit, size: 15 }
                                        span { "Edit" }
                                    }
                                    button {
                                        class: "btn btn-danger",
                                        r#type: "button",
                                        onclick: move |_| confirm_del.set(true),
                                        UiIcon { icon: Icon::Trash, size: 15 }
                                        span { "Hapus" }
                                    }
                                }
                            }
                        }

                        if confirm_del() {
                            div { class: "alert alert-error",
                                style: "justify-content:space-between;align-items:center;flex-wrap:wrap;",
                                span { "Hapus data skrining \"{s.patient_name}\"? Tindakan tidak dapat dibatalkan." }
                                div { class: "toolbar",
                                    button {
                                        class: "btn btn-sm btn-danger",
                                        r#type: "button",
                                        onclick: {
                                            let del = delete_with_photo.clone();
                                            let path = photo_for_delete.clone();
                                            move |_| del(path.clone())
                                        },
                                        "Ya, hapus"
                                    }
                                    button {
                                        class: "btn btn-sm",
                                        r#type: "button",
                                        onclick: move |_| confirm_del.set(false),
                                        "Batal"
                                    }
                                }
                            }
                        }

                        div { class: "toolbar", style: "margin-bottom:24px;",
                            StatusBadge { suspect: screening::is_suspect(&s) }
                            span { class: "hint", style: "display:inline-flex;align-items:center;gap:5px;",
                                UiIcon { icon: Icon::Clock, size: 14 }
                                "Diinput {fmt_datetime_id(s.created_at)}"
                            }
                        }

                        // Section A: Identity
                        div { class: "section-header-row",
                            span { class: "section-badge-a", "A" }
                            span { class: "section-header-text", "Identitas & Alamat" }
                        }

                        table { class: "detail-kv-table",
                            tbody {
                                tr {
                                    td { class: "detail-kv-label", "WNI" }
                                    td { class: "detail-kv-val", if s.patient_is_wni { "Ya" } else { "Tidak" } }
                                }
                                tr {
                                    td { class: "detail-kv-label", "Nama Peserta" }
                                    td { class: "detail-kv-val", style: "font-weight:700;", "{s.patient_name}" }
                                }
                                tr {
                                    td { class: "detail-kv-label", "NIK" }
                                    td { class: "detail-kv-val", style: "font-family:monospace;", "{text_or_dash(s.patient_nik.as_deref())}" }
                                }
                                tr {
                                    td { class: "detail-kv-label", "Jenis Kelamin" }
                                    td { class: "detail-kv-val",
                                        match s.patient_gender.as_deref() {
                                            Some("L") => "Laki-laki",
                                            Some("P") => "Perempuan",
                                            other => other.unwrap_or("-"),
                                        }
                                    }
                                }
                                tr {
                                    td { class: "detail-kv-label", "Tempat, Tgl Lahir" }
                                    td { class: "detail-kv-val", "{text_or_dash(s.patient_birth_place.as_deref())}, {fmt_date_id(s.patient_birth_date)}" }
                                }
                                tr {
                                    td { class: "detail-kv-label", "Umur" }
                                    td { class: "detail-kv-val", {s.patient_age.map(|a| format!("{a} tahun")).unwrap_or_else(|| "-".to_string())} }
                                }
                                tr {
                                    td { class: "detail-kv-label", "Fisik" }
                                    td { class: "detail-kv-val", "BB: {number_or_dash(s.patient_weight)} kg, TB: {number_or_dash(s.patient_height)} cm" }
                                }
                                tr {
                                    td { class: "detail-kv-label", "Nomor HP" }
                                    td { class: "detail-kv-val", "{text_or_dash(s.patient_phone.as_deref())}" }
                                }
                                tr {
                                    td { class: "detail-kv-label", "Alamat Lengkap" }
                                    td { class: "detail-kv-val",
                                        div { "{text_or_dash(s.patient_address_domisili.as_deref().or(Some(s.patient_address.as_str())))}" }
                                        div { class: "cell-sub",
                                            "RT {text_or_dash(s.patient_address_rt.as_deref())} / RW {text_or_dash(s.patient_address_rw.as_deref())} - {text_or_dash(s.patient_address_kelurahan.as_deref())}"
                                        }
                                        div { class: "cell-sub", "KTP: {text_or_dash(s.patient_address_ktp.as_deref())}" }
                                    }
                                }
                                if let Some(notes) = s.notes.clone().filter(|n| !n.trim().is_empty()) {
                                    tr {
                                        td { class: "detail-kv-label", "Catatan" }
                                        td { class: "detail-kv-val", "{notes}" }
                                    }
                                }
                            }
                        }

                        if let (Some(lat), Some(lng)) = (s.latitude, s.longitude) {
                            div { style: "margin-top:22px;",
                                h4 { style: "margin:0 0 12px;font-size:15px;font-weight:700;color:#1f2937;", "Lokasi Penginputan" }
                                div { class: "form-grid",
                                    div { class: "field span-6",
                                        label { "Latitude" }
                                        input { readonly: true, value: "{lat}" }
                                    }
                                    div { class: "field span-6",
                                        label { "Longitude" }
                                        input { readonly: true, value: "{lng}" }
                                    }
                                }
                                div { style: "margin-top:12px;display:flex;justify-content:flex-end;",
                                    button {
                                        class: "btn btn-outline-blue",
                                        r#type: "button",
                                        onclick: move |_| {
                                            let url = google_maps_url(lat, lng);
                                            if let Err(err) = open_url(&url) {
                                                notice_sig.set(Some(err));
                                            }
                                        },
                                        UiIcon { icon: Icon::Map, size: 16 }
                                        span { "Buka di Google Maps" }
                                    }
                                }
                            }
                        }

                        if let Some(photo_path) = s.photo_path.clone().filter(|p| !p.trim().is_empty()) {
                            hr { class: "divider" }
                            h4 { style: "margin:0 0 12px;font-size:15px;font-weight:700;color:#1f2937;", "Foto Dokumentasi" }
                            if let Some(url) = signed_photo_url {
                                div { style: "display:flex;flex-direction:column;gap:12px;align-items:flex-start;",
                                    img { class: "photo-preview", src: "{url}", alt: "Foto dokumentasi skrining" }
                                    button {
                                        class: "btn btn-sm btn-outline-blue",
                                        r#type: "button",
                                        onclick: move |_| {
                                            if let Err(err) = open_url(&url) {
                                                notice_sig.set(Some(err));
                                            }
                                        },
                                        UiIcon { icon: Icon::ExternalLink, size: 14 }
                                        span { "Buka Foto di Browser" }
                                    }
                                }
                            } else {
                                p { class: "hint", "Foto tersimpan di Supabase Storage ({photo_path}), gagal memuat tautan sementara." }
                            }
                        }

                        hr { class: "divider" }

                        // 2-Column Risk Factors & Symptoms matching screening-detail.blade.php
                        div { class: "grid-2",
                            div {
                                div { class: "section-header-row",
                                    span { class: "section-badge-1", "1" }
                                    span { class: "section-header-text", "Faktor Risiko & Riwayat" }
                                }
                                div { class: "qa-card",
                                    for (idx, (key, question)) in RISK_QUESTIONS.iter().enumerate() {
                                        {
                                            let is_yes = screening::answer_label(&s.answers, key) == "Ya";
                                            rsx! {
                                                div { class: "qa-item",
                                                    span { "{idx + 1}. {question}" }
                                                    span {
                                                        class: if is_yes { "badge badge-danger" } else { "badge badge-ok" },
                                                        if is_yes { "Ya" } else { "Tidak" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div {
                                div { class: "section-header-row",
                                    span { class: "section-badge-2", "2" }
                                    span { class: "section-header-text", "Gejala TBC (Penentu Suspek)" }
                                }
                                div { class: "qa-card",
                                    for (idx, (key, question)) in SYMPTOM_QUESTIONS.iter().enumerate() {
                                        {
                                            let is_yes = screening::answer_label(&s.answers, key) == "Ya";
                                            rsx! {
                                                div { class: "qa-item",
                                                    span { "{RISK_QUESTIONS.len() + idx + 1}. {question}" }
                                                    span {
                                                        class: if is_yes { "badge badge-danger" } else { "badge badge-ok" },
                                                        if is_yes { "Ya" } else { "Tidak" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                p { class: "hint", style: "margin-top:10px;font-style:italic;",
                                    "Hasil otomatis: minimal 1 jawaban \"Ya\" pada pertanyaan 11-15 langsung tercatat sebagai suspek."
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================== edit loader

#[component]
pub fn ScreeningEdit(id: Uuid, nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let client = ctx.client.clone();

    let data = use_resource(move || {
        let client = client.clone();
        let token = token.clone();
        async move {
            client
                .screening(&token, id)
                .await
                .map_err(|e| e.user_message())
        }
    });

    match data.cloned() {
        None => rsx! { Loading {} },
        Some(Err(message)) => rsx! { ErrorBox { message } },
        Some(Ok(None)) => rsx! {
            div { class: "glass-card empty",
                p { "Skrining tidak ditemukan." }
                button { class: "btn", r#type: "button", onclick: move |_| nav.set(Screen::Screenings), "Kembali" }
            }
        },
        Some(Ok(Some(s))) => rsx! { ScreeningForm { nav, existing: Some(s) } },
    }
}

// ============================================================== form

#[component]
pub fn ScreeningForm(nav: Signal<Screen>, existing: Option<Screening>) -> Element {
    let ctx = use_context::<AppContext>();
    let client = ctx.client.clone();
    let token = ctx.token().unwrap_or_default();
    let notice = ctx.notice;
    let kader_id = ctx.profile.cloned().map(|p| p.id).unwrap_or_default();

    let base = existing.as_ref().map(ScreeningInput::from);
    let existing_id = existing.as_ref().map(|s| s.id);

    let mut is_wni = use_signal(|| base.as_ref().map(|b| b.patient_is_wni).unwrap_or(true));
    let mut name = use_signal(|| base.as_ref().map(|b| b.patient_name.clone()).unwrap_or_default());
    let mut nik = use_signal(|| base.as_ref().and_then(|b| b.patient_nik.clone()).unwrap_or_default());
    let mut phone = use_signal(|| base.as_ref().and_then(|b| b.patient_phone.clone()).unwrap_or_default());
    let mut gender = use_signal(|| base.as_ref().and_then(|b| b.patient_gender.clone()).unwrap_or_default());
    let mut birth_place = use_signal(|| base.as_ref().and_then(|b| b.patient_birth_place.clone()).unwrap_or_default());
    let mut birth_date = use_signal(|| {
        base.as_ref()
            .and_then(|b| b.patient_birth_date)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default()
    });
    let mut age = use_signal(|| {
        base.as_ref()
            .and_then(|b| b.patient_age)
            .map(|a| a.to_string())
            .unwrap_or_default()
    });
    let mut weight = use_signal(|| num_input(base.as_ref().and_then(|b| b.patient_weight)));
    let mut height = use_signal(|| num_input(base.as_ref().and_then(|b| b.patient_height)));
    let mut rt = use_signal(|| base.as_ref().and_then(|b| b.patient_address_rt.clone()).unwrap_or_default());
    let mut rw = use_signal(|| base.as_ref().and_then(|b| b.patient_address_rw.clone()).unwrap_or_default());
    let mut kelurahan = use_signal(|| base.as_ref().and_then(|b| b.patient_address_kelurahan.clone()).unwrap_or_default());
    let mut domisili = use_signal(|| {
        base.as_ref()
            .and_then(|b| b.patient_address_domisili.clone().or_else(|| Some(b.patient_address.clone())))
            .unwrap_or_default()
    });
    let mut ktp_address = use_signal(|| base.as_ref().and_then(|b| b.patient_address_ktp.clone()).unwrap_or_default());
    let mut latitude = use_signal(|| num_input(base.as_ref().and_then(|b| b.latitude)));
    let mut longitude = use_signal(|| num_input(base.as_ref().and_then(|b| b.longitude)));
    let mut notes = use_signal(|| base.as_ref().and_then(|b| b.notes.clone()).unwrap_or_default());
    let mut answers = use_signal(|| base.as_ref().map(|b| b.answers.clone()).unwrap_or_default());
    let original_photo_path = base.as_ref().and_then(|b| b.photo_path.clone());
    let mut existing_photo_path = use_signal(|| base.as_ref().and_then(|b| b.photo_path.clone()));
    let mut picked_photo = use_signal(|| None::<PickedFile>);
    let mut ktp_same = use_signal(|| {
        let dom = base.as_ref().and_then(|b| b.patient_address_domisili.clone()).unwrap_or_default();
        let ktp = base.as_ref().and_then(|b| b.patient_address_ktp.clone()).unwrap_or_default();
        !dom.is_empty() && dom == ktp
    });
    let mut error = use_signal(|| None::<String>);
    let mut saving = use_signal(|| false);
    let mut gps_busy = use_signal(|| false);

    let kelurahan_client = client.clone();
    let kelurahan_token = token.clone();
    let kelurahan_options = use_resource(move || {
        let client = kelurahan_client.clone();
        let token = kelurahan_token.clone();
        async move {
            client
                .kelurahan_list(&token)
                .await
                .map_err(|e| e.user_message())
        }
    });

    let mut kelurahan_labels: Vec<String> = kelurahan_options
        .cloned()
        .and_then(|result| result.ok())
        .map(|list| list.iter().map(|p| p.kelurahan_label()).collect())
        .unwrap_or_default();
    let current_kelurahan = kelurahan();
    if !current_kelurahan.is_empty() && !kelurahan_labels.iter().any(|l| l == &current_kelurahan) {
        kelurahan_labels.push(current_kelurahan);
    }

    let mut on_birth_date = move |value: String| {
        birth_date.set(value.clone());
        if let Ok(date) = NaiveDate::parse_from_str(&value, "%Y-%m-%d") {
            if let Some(computed) = age_from(date) {
                age.set(computed.to_string());
                answers
                    .write()
                    .insert("lansia".into(), if computed >= 66 { "ya" } else { "tidak" }.into());
            }
        }
    };

    let mut on_same = move |checked: bool| {
        ktp_same.set(checked);
        if checked {
            ktp_address.set(domisili());
        }
    };

    let choose_photo = move |_| {
        error.set(None);
        spawn(async move {
            match pick_file(
                "Pilih foto dokumentasi (PNG/JPG/WEBP)",
                "Gambar",
                &["png", "jpg", "jpeg", "webp"],
            )
            .await
            {
                Ok(Some(file)) => {
                    if file.bytes.len() > MAX_SCREENING_PHOTO_BYTES {
                        error.set(Some("Ukuran foto dokumentasi maksimal 10 MB.".into()));
                        return;
                    }
                    picked_photo.set(Some(file));
                }
                Ok(None) => {}
                Err(err) => error.set(Some(err)),
            }
        });
    };

    let remove_photo = move |_| {
        picked_photo.set(None);
        existing_photo_path.set(None);
    };

    let submit = move |evt: FormEvent| {
        evt.prevent_default();
        if saving() {
            return;
        }
        error.set(None);

        let mut input = match collect_input(
            is_wni(),
            &name(),
            &nik(),
            &phone(),
            &gender(),
            &birth_place(),
            &birth_date(),
            &age(),
            &weight(),
            &height(),
            &rt(),
            &rw(),
            &kelurahan(),
            &domisili(),
            &ktp_address(),
            &latitude(),
            &longitude(),
            &notes(),
            &answers(),
        ) {
            Ok(input) => input,
            Err(message) => {
                error.set(Some(message));
                return;
            }
        };

        saving.set(true);
        let client = client.clone();
        let token = token.clone();
        let mut notice = notice;
        let photo_file = picked_photo();
        let kept_photo = existing_photo_path();
        let prev_photo = original_photo_path.clone();

        spawn(async move {
            let mut uploaded_path = None::<String>;
            if let Some(file) = photo_file {
                let object_path = format!(
                    "{kader_id}/{}-{}",
                    Uuid::new_v4(),
                    sanitize_filename(&file.name)
                );
                match client
                    .upload_object(
                        &token,
                        BUCKET_SCREENING_PHOTOS,
                        &object_path,
                        file.bytes,
                        &file.mime,
                        false,
                    )
                    .await
                {
                    Ok(path) => {
                        uploaded_path = Some(path.clone());
                        input.photo_path = Some(path);
                    }
                    Err(err) => {
                        error.set(Some(err.user_message()));
                        saving.set(false);
                        return;
                    }
                }
            } else {
                input.photo_path = kept_photo;
            }

            let result = match existing_id {
                Some(id) => client.update_screening(&token, id, &input).await,
                None => client.create_screening(&token, kader_id, &input).await,
            };
            match result {
                Ok(saved) => {
                    if let Some(old_path) = prev_photo.filter(|p| {
                        !p.trim().is_empty() && Some(p.as_str()) != saved.photo_path.as_deref()
                    }) {
                        let _ = client
                            .delete_object(&token, BUCKET_SCREENING_PHOTOS, &old_path)
                            .await;
                    }
                    notice.set(Some(if existing_id.is_some() {
                        "Skrining pasien telah diperbarui.".into()
                    } else {
                        "Skrining pasien telah dicatat.".into()
                    }));
                    saving.set(false);
                    match existing_id {
                        Some(id) => nav.set(Screen::Detail(id)),
                        None => nav.set(Screen::Screenings),
                    }
                }
                Err(error_value) => {
                    if let Some(new_path) = uploaded_path {
                        let _ = client
                            .delete_object(&token, BUCKET_SCREENING_PHOTOS, &new_path)
                            .await;
                    }
                    error.set(Some(error_value.user_message()));
                    saving.set(false);
                }
            }
        });
    };

    let valid_coords = parse_optional_f64(&latitude(), "Latitude", -90.0, 90.0)
        .ok()
        .flatten()
        .zip(parse_optional_f64(&longitude(), "Longitude", -180.0, 180.0).ok().flatten());

    rsx! {
        form { class: "glass-card", onsubmit: submit,
            div { class: "card-head",
                div {
                    h3 { class: "card-title",
                        if existing_id.is_some() { "Ubah Skrining Pasien" } else { "Tambah Skrining Pasien" }
                    }
                    p { class: "card-sub", "Lengkapi identitas pasien dan isi pertanyaan skrining." }
                }
                div { style: "display:flex;align-items:center;gap:8px;",
                    span { class: "section-badge-a", "A" }
                    span { class: "section-header-text", "Identitas & Alamat" }
                }
            }

            if let Some(message) = error() {
                div { class: "alert alert-error",
                    UiIcon { icon: Icon::Alert, size: 18 }
                    span { "{message}" }
                }
            }

            div { class: "form-grid",
                div { class: "field span-4",
                    label { "WNI" }
                    select {
                        value: if is_wni() { "1" } else { "0" },
                        onchange: move |e| is_wni.set(e.value() == "1"),
                        option { value: "1", "Ya" }
                        option { value: "0", "Tidak" }
                    }
                }
                div { class: "field span-8",
                    label { "Nama Peserta" }
                    input {
                        placeholder: "Nama sesuai KTP",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                }
                div { class: "field span-6",
                    label { "NIK" }
                    input {
                        inputmode: "numeric",
                        placeholder: if is_wni() { "Wajib untuk WNI (angka saja)" } else { "Opsional (angka saja)" },
                        value: "{nik}",
                        oninput: move |e| nik.set(digits_only(&e.value())),
                    }
                }
                div { class: "field span-6",
                    label { "Jenis Kelamin" }
                    select {
                        value: "{gender}",
                        onchange: move |e| gender.set(e.value()),
                        option { value: "", "Pilih" }
                        option { value: "L", "Laki-laki" }
                        option { value: "P", "Perempuan" }
                    }
                }
                div { class: "field span-4",
                    label { "Tempat Lahir" }
                    input {
                        placeholder: "Contoh: Surakarta",
                        value: "{birth_place}",
                        oninput: move |e| birth_place.set(e.value()),
                    }
                }
                div { class: "field span-4",
                    label { "Tanggal Lahir" }
                    input {
                        r#type: "date",
                        value: "{birth_date}",
                        onchange: move |e| on_birth_date(e.value()),
                    }
                }
                div { class: "field span-4",
                    label { "Umur (tahun)" }
                    input {
                        r#type: "number",
                        readonly: true,
                        value: "{age}",
                    }
                }
                div { class: "field span-3",
                    label { "Berat Badan (kg)" }
                    input {
                        r#type: "number",
                        step: "0.1",
                        min: "0",
                        value: "{weight}",
                        oninput: move |e| weight.set(e.value()),
                    }
                }
                div { class: "field span-3",
                    label { "Tinggi Badan (cm)" }
                    input {
                        r#type: "number",
                        step: "0.1",
                        min: "0",
                        value: "{height}",
                        oninput: move |e| height.set(e.value()),
                    }
                }
                div { class: "field span-6",
                    label { "Nomor HP (opsional)" }
                    input {
                        inputmode: "numeric",
                        placeholder: "Nomor HP (angka saja)",
                        value: "{phone}",
                        oninput: move |e| phone.set(digits_only(&e.value())),
                    }
                }

                div { class: "field span-4",
                    label { "RT" }
                    input {
                        inputmode: "numeric",
                        maxlength: "3",
                        placeholder: "001",
                        value: "{rt}",
                        oninput: move |e| rt.set(digits_only(&e.value()).chars().take(3).collect::<String>()),
                    }
                }
                div { class: "field span-4",
                    label { "RW" }
                    input {
                        inputmode: "numeric",
                        maxlength: "3",
                        placeholder: "001",
                        value: "{rw}",
                        oninput: move |e| rw.set(digits_only(&e.value()).chars().take(3).collect::<String>()),
                    }
                }
                div { class: "field span-4",
                    label { "Kelurahan" }
                    select {
                        value: "{kelurahan}",
                        onchange: move |e| kelurahan.set(e.value()),
                        option { value: "", "Pilih kelurahan" }
                        for label in kelurahan_labels.iter() {
                            option {
                                value: "{label}",
                                selected: *label == kelurahan(),
                                "{label}"
                            }
                        }
                    }
                }

                div { class: "field span-6",
                    label { "Alamat Domisili" }
                    input {
                        placeholder: "Alamat tempat tinggal sekarang",
                        value: "{domisili}",
                        oninput: move |e| {
                            let value = e.value();
                            domisili.set(value.clone());
                            if ktp_same() {
                                ktp_address.set(value);
                            }
                        },
                    }
                }
                div { class: "field span-6",
                    label { "Alamat KTP" }
                    input {
                        readonly: ktp_same(),
                        placeholder: "Alamat sesuai KTP",
                        value: "{ktp_address}",
                        oninput: move |e| ktp_address.set(e.value()),
                    }
                    label { class: "checkline",
                        input {
                            r#type: "checkbox",
                            checked: ktp_same(),
                            onchange: move |e| on_same(e.checked()),
                        }
                        span { "Sama dengan alamat Domisili" }
                    }
                }
            }

            hr { class: "divider" }

            h4 { style: "margin:0 0 14px;font-size:16px;font-weight:700;color:#1f2937;", "Lokasi & Dokumentasi" }
            div { class: "form-grid",
                div { class: "field span-4",
                    label { "Latitude (opsional)" }
                    input {
                        placeholder: "-7.5755",
                        value: "{latitude}",
                        oninput: move |e| latitude.set(e.value()),
                    }
                }
                div { class: "field span-4",
                    label { "Longitude (opsional)" }
                    input {
                        placeholder: "110.8243",
                        value: "{longitude}",
                        oninput: move |e| longitude.set(e.value()),
                    }
                }
                div { class: "field span-4",
                    label { "Catatan (opsional)" }
                    input {
                        placeholder: "Catatan tambahan",
                        value: "{notes}",
                        oninput: move |e| notes.set(e.value()),
                    }
                }

                div { class: "field span-12",
                    div { class: "toolbar",
                        button {
                            class: "btn btn-sm btn-secondary",
                            r#type: "button",
                            disabled: gps_busy(),
                            onclick: move |_| {
                                if gps_busy() {
                                    return;
                                }
                                error.set(None);
                                gps_busy.set(true);
                                let mut notice_sig = notice;
                                spawn(async move {
                                    match request_gps_location().await {
                                        Ok((lat, lng)) => {
                                            latitude.set(format!("{lat:.6}"));
                                            longitude.set(format!("{lng:.6}"));
                                            notice_sig.set(Some(
                                                "Koordinat GPS berhasil diambil.".to_string(),
                                            ));
                                        }
                                        Err(err) => error.set(Some(err)),
                                    }
                                    gps_busy.set(false);
                                });
                            },
                            UiIcon { icon: Icon::MapPin, size: 14 }
                            span {
                                if gps_busy() { "Mengambil GPS…" } else { "Ambil Lokasi GPS" }
                            }
                        }

                        if let Some((lat, lng)) = valid_coords {
                            button {
                                class: "btn btn-sm btn-outline-blue",
                                r#type: "button",
                                onclick: move |_| {
                                    let url = google_maps_url(lat, lng);
                                    if let Err(err) = open_url(&url) {
                                        error.set(Some(err));
                                    }
                                },
                                UiIcon { icon: Icon::ExternalLink, size: 14 }
                                span { "Lihat Koordinat di Google Maps" }
                            }
                        }
                    }
                }

                div { class: "field span-12",
                    label { "Foto Dokumentasi (opsional, Supabase Storage)" }
                    div { class: "toolbar",
                        button {
                            class: "btn",
                            r#type: "button",
                            onclick: choose_photo,
                            UiIcon { icon: Icon::Image, size: 16 }
                            span { "Pilih Foto" }
                        }
                        if let Some(file) = picked_photo() {
                            span { class: "hint", "{file.name} ({file.bytes.len() / 1024} KB)" }
                            button {
                                class: "btn btn-sm btn-danger",
                                r#type: "button",
                                onclick: remove_photo,
                                "Hapus Foto"
                            }
                        } else if let Some(path) = existing_photo_path() {
                            span { class: "hint",
                                {format!("Terpasang: {}", path.rsplit('/').next().unwrap_or(&path))}
                            }
                            button {
                                class: "btn btn-sm btn-danger",
                                r#type: "button",
                                onclick: remove_photo,
                                "Hapus Foto"
                            }
                        } else {
                            span { class: "hint", "PNG/JPG/WEBP, maksimal 10 MB." }
                        }
                    }
                }
            }

            hr { class: "divider" }

            h4 { style: "margin:0 0 18px;font-size:16px;font-weight:700;color:#1f2937;", "Pertanyaan Skrining" }

            div { class: "section-header-row",
                span { class: "section-badge-1", "1" }
                span { class: "section-header-text", "Faktor Risiko & Riwayat" }
            }
            div { class: "grid-2", style: "margin-bottom:24px;",
                div { style: "display:flex;flex-direction:column;gap:12px;",
                    for (index, (key, label)) in RISK_QUESTIONS.iter().copied().enumerate().take(5) {
                        QuestionRow {
                            num: index + 1,
                            key_name: key.to_string(),
                            label: label.to_string(),
                            answers,
                        }
                    }
                }
                div { style: "display:flex;flex-direction:column;gap:12px;",
                    for (index, (key, label)) in RISK_QUESTIONS.iter().copied().enumerate().skip(5) {
                        QuestionRow {
                            num: index + 1,
                            key_name: key.to_string(),
                            label: label.to_string(),
                            answers,
                        }
                    }
                }
            }

            hr { class: "divider" }

            div { class: "section-header-row",
                span { class: "section-badge-2", "2" }
                span { class: "section-header-text", "Gejala TBC (Penentu Suspek)" }
            }
            div { style: "display:flex;flex-direction:column;gap:12px;",
                for (index, (key, label)) in SYMPTOM_QUESTIONS.iter().copied().enumerate() {
                    QuestionRow {
                        num: RISK_QUESTIONS.len() + index + 1,
                        key_name: key.to_string(),
                        label: label.to_string(),
                        answers,
                    }
                }
            }

            div { class: "alert alert-info", style: "margin-top:18px;justify-content:center;font-style:italic;",
                UiIcon { icon: Icon::Info, size: 17 }
                span { "Hasil otomatis: minimal 1 jawaban \"Ya\" pada pertanyaan 11-15 langsung tercatat sebagai suspek." }
            }

            div { class: "toolbar", style: "justify-content:flex-end;margin-top:20px;",
                button {
                    class: "btn",
                    r#type: "button",
                    onclick: move |_| {
                        match existing_id {
                            Some(id) => nav.set(Screen::Detail(id)),
                            None => nav.set(Screen::Screenings),
                        }
                    },
                    "Batal"
                }
                button {
                    class: "glass-button-cta",
                    r#type: "submit",
                    disabled: saving(),
                    UiIcon { icon: Icon::Save, size: 16 }
                    span {
                        if saving() {
                            "Menyimpan…"
                        } else if existing_id.is_some() {
                            "Simpan Perubahan"
                        } else {
                            "Simpan Skrining"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn QuestionRow(
    num: usize,
    key_name: String,
    label: String,
    answers: Signal<Answers>,
) -> Element {
    let val = answers.read().get(&key_name).cloned().unwrap_or_default();
    let k_yes = key_name.clone();
    let k_no = key_name.clone();
    rsx! {
        div { class: "q-row",
            span { class: "q-label", "{num}. {label}" }
            div { class: "q-options",
                label { class: "radio-pill",
                    input {
                        r#type: "radio",
                        name: "{key_name}",
                        checked: val == "ya",
                        onchange: move |_| {
                            answers.write().insert(k_yes.clone(), "ya".into());
                        },
                    }
                    span { "Ya" }
                }
                label { class: "radio-pill",
                    input {
                        r#type: "radio",
                        name: "{key_name}",
                        checked: val == "tidak",
                        onchange: move |_| {
                            answers.write().insert(k_no.clone(), "tidak".into());
                        },
                    }
                    span { "Tidak" }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_input(
    is_wni: bool,
    name: &str,
    nik: &str,
    phone: &str,
    gender: &str,
    birth_place: &str,
    birth_date: &str,
    age: &str,
    weight: &str,
    height: &str,
    rt: &str,
    rw: &str,
    kelurahan: &str,
    domisili: &str,
    ktp_address: &str,
    latitude: &str,
    longitude: &str,
    notes: &str,
    answers: &Answers,
) -> Result<ScreeningInput, String> {
    let name = name.trim();
    if name.len() < 2 {
        return Err("Nama peserta wajib diisi.".into());
    }
    if gender.trim().is_empty() {
        return Err("Pilih jenis kelamin.".into());
    }
    if birth_place.trim().is_empty() {
        return Err("Tempat lahir wajib diisi.".into());
    }
    let birth = NaiveDate::parse_from_str(birth_date.trim(), "%Y-%m-%d")
        .map_err(|_| "Tanggal lahir wajib diisi dengan benar.".to_string())?;
    let age: i32 = age
        .trim()
        .parse()
        .map_err(|_| "Umur tidak valid.".to_string())?;
    if !(0..=150).contains(&age) {
        return Err("Umur harus antara 0 dan 150 tahun.".into());
    }
    if domisili.trim().is_empty() {
        return Err("Alamat domisili wajib diisi.".into());
    }
    if ktp_address.trim().is_empty() {
        return Err("Alamat KTP wajib diisi.".into());
    }
    let rt = rt.trim();
    let rw = rw.trim();
    if rt.is_empty() || rt.len() > 3 || !rt.chars().all(|c| c.is_ascii_digit()) {
        return Err("RT wajib berupa angka (maksimal 3 digit).".into());
    }
    if rw.is_empty() || rw.len() > 3 || !rw.chars().all(|c| c.is_ascii_digit()) {
        return Err("RW wajib berupa angka (maksimal 3 digit).".into());
    }
    if kelurahan.trim().is_empty() {
        return Err("Pilih kelurahan.".into());
    }
    let weight: f64 = weight
        .trim()
        .replace(',', ".")
        .parse()
        .map_err(|_| "Berat badan wajib berupa angka.".to_string())?;
    let height: f64 = height
        .trim()
        .replace(',', ".")
        .parse()
        .map_err(|_| "Tinggi badan wajib berupa angka.".to_string())?;
    if weight < 0.0 || height < 0.0 {
        return Err("Berat dan tinggi badan tidak boleh negatif.".into());
    }

    let nik = nik.trim();
    if is_wni && nik.is_empty() {
        return Err("NIK wajib diisi untuk WNI.".into());
    }
    if !nik.is_empty() && !nik.chars().all(|c| c.is_ascii_digit()) {
        return Err("NIK harus berupa angka saja.".into());
    }
    let phone = phone.trim();
    if !phone.is_empty() && !phone.chars().all(|c| c.is_ascii_digit()) {
        return Err("Nomor HP harus berupa angka saja.".into());
    }

    let mut complete = Answers::new();
    for (key, _) in RISK_QUESTIONS.iter().chain(SYMPTOM_QUESTIONS.iter()) {
        let value = answers.get(*key).map(String::as_str).unwrap_or("");
        if value != "ya" && value != "tidak" {
            return Err("Semua pertanyaan skrining wajib dijawab.".into());
        }
        complete.insert((*key).to_string(), value.to_string());
    }

    let latitude = parse_optional_f64(latitude, "Latitude", -90.0, 90.0)?;
    let longitude = parse_optional_f64(longitude, "Longitude", -180.0, 180.0)?;

    let kelurahan_clean = {
        let title = title_case(kelurahan.trim());
        if title.to_lowercase().starts_with("kelurahan ") {
            title
        } else {
            format!("Kelurahan {title}")
        }
    };

    Ok(ScreeningInput {
        patient_is_wni: is_wni,
        patient_name: name.to_string(),
        patient_nik: optional(nik),
        patient_phone: optional(phone),
        patient_address: domisili.trim().to_string(),
        patient_gender: Some(gender.trim().to_string()),
        patient_birth_place: Some(birth_place.trim().to_string()),
        patient_birth_date: Some(birth),
        patient_age: Some(age),
        patient_address_ktp: Some(ktp_address.trim().to_string()),
        patient_address_domisili: Some(domisili.trim().to_string()),
        patient_address_rt: Some(rt.to_string()),
        patient_address_rw: Some(rw.to_string()),
        patient_address_kelurahan: Some(kelurahan_clean),
        patient_weight: Some(weight),
        patient_height: Some(height),
        notes: optional(notes),
        latitude,
        longitude,
        photo_path: None,
        answers: complete,
    })
}

fn optional(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn parse_optional_f64(
    value: &str,
    label: &str,
    min: f64,
    max: f64,
) -> Result<Option<f64>, String> {
    let value = value.trim().replace(',', ".");
    if value.is_empty() {
        return Ok(None);
    }
    let parsed: f64 = value
        .parse()
        .map_err(|_| format!("{label} harus berupa angka."))?;
    if !(min..=max).contains(&parsed) {
        return Err(format!("{label} harus antara {min} dan {max}."));
    }
    Ok(Some(parsed))
}

fn digits_only(value: &str) -> String {
    value.chars().filter(|c| c.is_ascii_digit()).collect()
}

fn num_input(value: Option<f64>) -> String {
    match value {
        Some(v) if (v.fract()).abs() < f64::EPSILON => format!("{v:.0}"),
        Some(v) => format!("{v:.1}"),
        None => String::new(),
    }
}

fn age_from(birth: NaiveDate) -> Option<i32> {
    let today = Utc::now().date_naive();
    if birth > today {
        return None;
    }
    let mut age = today.year() - birth.year();
    if (today.month(), today.day()) < (birth.month(), birth.day()) {
        age -= 1;
    }
    Some(age)
}
