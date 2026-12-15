use chrono::{DateTime, Datelike, Utc};
use dioxus::prelude::*;
use situba_core::screening::{is_suspect, symptom_count, unique_patient_count};
use situba_core::{Profile, Role, Screening};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{
    fmt_date_short_id, fmt_time_wib, text_or_dash, ErrorBox, Loading,
};
use crate::ui::icons::{Icon, UiIcon};
use crate::ui::shell::Screen;

#[component]
pub fn Dashboard(nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let profile = ctx.profile.cloned();
    let role = profile.as_ref().map(|p| p.role).unwrap_or(Role::Kader);
    let my_id = profile.as_ref().map(|p| p.id).unwrap_or_default();
    let has_supervisor = profile
        .as_ref()
        .and_then(|p| p.supervisor_id)
        .is_some();
    let first_name = profile
        .as_ref()
        .and_then(|p| p.name.split_whitespace().next())
        .unwrap_or("Kader")
        .to_string();

    let data = use_resource(move || {
        let client = ctx.client.clone();
        let token = token.clone();
        async move {
            let screenings = client
                .all_screenings(&token)
                .await
                .map_err(|e| e.user_message())?;
            let profiles = if role == Role::Kader {
                Vec::new()
            } else {
                client
                    .managed_profiles(&token)
                    .await
                    .map_err(|e| e.user_message())?
            };
            Ok::<(Vec<Screening>, Vec<Profile>), String>((screenings, profiles))
        }
    });

    match data.cloned() {
        None => rsx! { Loading {} },
        Some(Err(message)) => rsx! { ErrorBox { message } },
        Some(Ok((rows, profiles))) => rsx! {
            DashboardBody { rows, profiles, role, my_id, has_supervisor, first_name, nav }
        },
    }
}

struct StatCardSpec {
    label: String,
    value: String,
    trend: String,
    subtitle: String,
    trend_kind: &'static str,
    icon: Icon,
    target: Screen,
}

#[derive(Clone, PartialEq)]
struct MonthBucket {
    key: String,
    label: String,
    total: usize,
    suspect: usize,
    non_suspect: usize,
}

#[component]
fn DashboardBody(
    rows: Vec<Screening>,
    profiles: Vec<Profile>,
    role: Role,
    my_id: Uuid,
    has_supervisor: bool,
    first_name: String,
    nav: Signal<Screen>,
) -> Element {
    let mut selected_rw = use_signal(|| "ALL".to_string());
    let now = Utc::now();
    let mut sorted_rows = rows.clone();
    sorted_rows.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    let total = sorted_rows.len();
    let unique_patients = unique_patient_count(&sorted_rows);
    let suspects = sorted_rows.iter().filter(|s| is_suspect(s)).count();

    let month_key = now.format("%Y-%m").to_string();
    let this_month_rows: Vec<&Screening> = sorted_rows
        .iter()
        .filter(|s| {
            s.created_at
                .map(|d| d.format("%Y-%m").to_string() == month_key)
                .unwrap_or(false)
        })
        .collect();
    let this_month = this_month_rows.len();
    let suspect_this_month = this_month_rows.iter().filter(|s| is_suspect(s)).count();

    let binaan_kel_ids: HashSet<Uuid> = profiles
        .iter()
        .filter(|p| p.role == Role::Kelurahan && p.supervisor_id == Some(my_id))
        .map(|p| p.id)
        .collect();
    let kader_count = match role {
        Role::Puskesmas => profiles
            .iter()
            .filter(|p| {
                p.role == Role::Kader
                    && match p.kelurahan_user_id {
                        Some(kid) => binaan_kel_ids.contains(&kid),
                        None => p.supervisor_id == Some(my_id),
                    }
            })
            .count(),
        Role::Kelurahan => profiles
            .iter()
            .filter(|p| p.role == Role::Kader && p.kelurahan_user_id == Some(my_id))
            .count(),
        Role::Pemda => profiles.iter().filter(|p| p.role == Role::Kader).count(),
        Role::Kader => 0,
    };
    let active_users = profiles.iter().filter(|p| p.is_active).count();
    let inactive_users = profiles.len().saturating_sub(active_users);
    let kelurahan_binaan = binaan_kel_ids.len();

    let mut kader_map: BTreeMap<Uuid, String> = BTreeMap::new();
    for p in profiles.iter() {
        kader_map.insert(p.id, p.name.clone());
    }

    // Zona Waspada: kelurahan with highest suspect count
    let mut kelurahan_suspects: BTreeMap<String, usize> = BTreeMap::new();
    for s in sorted_rows.iter().filter(|s| is_suspect(s)) {
        let area = s
            .patient_address_kelurahan
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .unwrap_or("Tidak diketahui")
            .to_string();
        *kelurahan_suspects.entry(area).or_insert(0) += 1;
    }
    let top_kelurahan = kelurahan_suspects
        .into_iter()
        .max_by_key(|(_, count)| *count);

    let latest = sorted_rows.first();
    let notif_time = latest
        .map(|s| fmt_date_short_id(s.created_at))
        .unwrap_or_else(|| "Info".to_string());
    let notif_text = match latest {
        Some(s) => format!("Skrining terbaru: {} ({})", s.patient_name, text_or_dash(s.patient_address_kelurahan.as_deref())),
        None => "Belum ada laporan skrining yang masuk hari ini.".to_string(),
    };

    let month_label = format!("{} {}", month_short_id(now.month()), now.year());
    let cards: Vec<StatCardSpec> = match role {
        Role::Kader => vec![
            StatCardSpec {
                label: "Skrining Dicatat".into(),
                value: total.to_string(),
                trend: format!("{unique_patients} Pasien"),
                subtitle: "terdata".into(),
                trend_kind: "ok",
                icon: Icon::Stethoscope,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Suspek Ditemukan".into(),
                value: suspects.to_string(),
                trend: "Indikasi TBC".into(),
                subtitle: "perlu tindak lanjut".into(),
                trend_kind: "danger",
                icon: Icon::Alert,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Kinerja Bulan Ini".into(),
                value: this_month.to_string(),
                trend: month_label.clone(),
                subtitle: format!("{suspect_this_month} suspek"),
                trend_kind: "info",
                icon: Icon::Chart,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Materi Edukasi".into(),
                value: "Panduan".into(),
                trend: "Lembar Balik".into(),
                subtitle: "siap digunakan".into(),
                trend_kind: "ok",
                icon: Icon::BookOpen,
                target: Screen::Materials,
            },
        ],
        Role::Puskesmas => vec![
            StatCardSpec {
                label: "Skrining Tercatat".into(),
                value: total.to_string(),
                trend: format!("{unique_patients} Pasien"),
                subtitle: "wilayah binaan".into(),
                trend_kind: "ok",
                icon: Icon::Stethoscope,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Suspek TBC".into(),
                value: suspects.to_string(),
                trend: format!("{suspect_this_month} bulan ini"),
                subtitle: "indikasi positif".into(),
                trend_kind: "danger",
                icon: Icon::Alert,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Kader Mitra".into(),
                value: kader_count.to_string(),
                trend: "Petugas Aktif".into(),
                subtitle: "di lapangan".into(),
                trend_kind: "info",
                icon: Icon::Group,
                target: Screen::Kaders,
            },
            StatCardSpec {
                label: "Kelurahan Binaan".into(),
                value: kelurahan_binaan.to_string(),
                trend: "Mitra Aktif".into(),
                subtitle: "terhubung".into(),
                trend_kind: "ok",
                icon: Icon::Community,
                target: Screen::KelurahanBinaan,
            },
        ],
        Role::Kelurahan => vec![
            StatCardSpec {
                label: "Skrining Tercatat".into(),
                value: total.to_string(),
                trend: format!("{unique_patients} Pasien"),
                subtitle: "terdata".into(),
                trend_kind: "ok",
                icon: Icon::Stethoscope,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Total Suspek".into(),
                value: suspects.to_string(),
                trend: "Semua waktu".into(),
                subtitle: "akumulasi kasus".into(),
                trend_kind: "danger",
                icon: Icon::Alert,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Suspek Bulan Ini".into(),
                value: suspect_this_month.to_string(),
                trend: month_label.clone(),
                subtitle: "indikasi TBC".into(),
                trend_kind: "info",
                icon: Icon::Chart,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Total Kader".into(),
                value: kader_count.to_string(),
                trend: "Mitra lapangan".into(),
                subtitle: "aktif di wilayah".into(),
                trend_kind: "ok",
                icon: Icon::Group,
                target: Screen::Kaders,
            },
        ],
        Role::Pemda => vec![
            StatCardSpec {
                label: "Pengguna Aktif".into(),
                value: active_users.to_string(),
                trend: format!("{inactive_users} nonaktif"),
                subtitle: "akun terdaftar".into(),
                trend_kind: "info",
                icon: Icon::ShieldUser,
                target: Screen::Users,
            },
            StatCardSpec {
                label: "Skrining Total".into(),
                value: total.to_string(),
                trend: format!("{unique_patients} Pasien"),
                subtitle: "data masuk".into(),
                trend_kind: "ok",
                icon: Icon::Stethoscope,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Suspek TBC".into(),
                value: suspects.to_string(),
                trend: "Indikasi Positif".into(),
                subtitle: "perlu tindak lanjut".into(),
                trend_kind: "danger",
                icon: Icon::Alert,
                target: Screen::Screenings,
            },
            StatCardSpec {
                label: "Total Kader".into(),
                value: kader_count.to_string(),
                trend: "Petugas Lapangan".into(),
                subtitle: "lintas wilayah".into(),
                trend_kind: "ok",
                icon: Icon::Group,
                target: Screen::Users,
            },
        ],
    };

    let mut months = last_months(now);
    for bucket in months.iter_mut() {
        for s in sorted_rows.iter() {
            let matches = s
                .created_at
                .map(|d| d.format("%Y-%m").to_string() == bucket.key)
                .unwrap_or(false);
            if matches {
                bucket.total += 1;
                if is_suspect(s) {
                    bucket.suspect += 1;
                } else {
                    bucket.non_suspect += 1;
                }
            }
        }
    }

    let recent: Vec<&Screening> = sorted_rows.iter().take(5).collect();
    let recent_suspect_count = recent.iter().filter(|s| is_suspect(s)).count();

    // Pemda: Persebaran per Kelurahan (top 8 by total screenings)
    let mut kel_agg: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for s in sorted_rows.iter() {
        if let Some(area) = s
            .patient_address_kelurahan
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            let entry = kel_agg.entry(area.to_string()).or_insert((0, 0));
            if is_suspect(s) {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }
    let mut kelurahan_bars: Vec<(String, usize, usize)> = kel_agg
        .into_iter()
        .map(|(label, (sus, ok))| (label, sus, ok))
        .collect();
    kelurahan_bars.sort_by(|a, b| (b.1 + b.2).cmp(&(a.1 + a.2)).then_with(|| a.0.cmp(&b.0)));
    kelurahan_bars.truncate(8);

    // Kelurahan: Top Kader Skrining + RW/RT distribution
    let mut kader_agg: BTreeMap<Uuid, (usize, usize)> = BTreeMap::new();
    for s in sorted_rows.iter() {
        let entry = kader_agg.entry(s.kader_id).or_insert((0, 0));
        if is_suspect(s) {
            entry.0 += 1;
        } else {
            entry.1 += 1;
        }
    }
    let mut top_kader_bars: Vec<(String, usize, usize)> = kader_agg
        .into_iter()
        .map(|(kid, (sus, ok))| {
            let label = kader_map
                .get(&kid)
                .cloned()
                .unwrap_or_else(|| "Kader".to_string());
            (label, sus, ok)
        })
        .collect();
    top_kader_bars.sort_by(|a, b| (b.1 + b.2).cmp(&(a.1 + a.2)).then_with(|| a.0.cmp(&b.0)));
    top_kader_bars.truncate(8);

    let mut rw_set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for s in sorted_rows.iter() {
        if let Some(rw) = clean_code(s.patient_address_rw.as_deref()) {
            rw_set.insert(rw);
        }
    }
    let rw_options: Vec<String> = rw_set.into_iter().collect();

    let active_rw = selected_rw();
    let mut rw_rt_agg: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    if active_rw == "ALL" {
        for s in sorted_rows.iter() {
            let key = clean_code(s.patient_address_rw.as_deref())
                .map(|v| format!("RW {v}"))
                .unwrap_or_else(|| "Tanpa RW".to_string());
            let entry = rw_rt_agg.entry(key).or_insert((0, 0));
            if is_suspect(s) {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    } else {
        for s in sorted_rows.iter() {
            if clean_code(s.patient_address_rw.as_deref()).as_deref() == Some(active_rw.as_str()) {
                let key = clean_code(s.patient_address_rt.as_deref())
                    .map(|v| format!("RT {v}"))
                    .unwrap_or_else(|| "Tanpa RT".to_string());
                let entry = rw_rt_agg.entry(key).or_insert((0, 0));
                if is_suspect(s) {
                    entry.0 += 1;
                } else {
                    entry.1 += 1;
                }
            }
        }
    }
    let mut rw_rt_bars: Vec<(String, usize, usize)> = rw_rt_agg
        .into_iter()
        .map(|(label, (sus, ok))| (label, sus, ok))
        .collect();
    rw_rt_bars.sort_by(|a, b| {
        let a_empty = a.0.starts_with("Tanpa ");
        let b_empty = b.0.starts_with("Tanpa ");
        a_empty.cmp(&b_empty).then_with(|| a.0.cmp(&b.0))
    });

    rsx! {
        if role == Role::Kelurahan && !has_supervisor {
            div { class: "alert alert-warn", style: "justify-content:space-between;flex-wrap:wrap;gap:12px;",
                div { style: "display:flex;align-items:center;gap:10px;",
                    UiIcon { icon: Icon::Alert, size: 18 }
                    span { "Akun Anda belum disetujui oleh Puskesmas. Silakan ajukan kemitraan di menu Puskesmas Mitra." }
                }
                button {
                    class: "btn btn-secondary btn-sm",
                    onclick: move |_| nav.set(Screen::Puskesmas),
                    UiIcon { icon: Icon::Link, size: 14 }
                    span { "Buka Puskesmas Mitra" }
                }
            }
        }

        // Hero Glass Card matching dashboard.blade.php
        section { class: "glass-card hero-card",
            div { class: "hero-grid",
                div {
                    span { class: "hero-pill", "Dashboard Overview" }
                    h2 { class: "hero-title", "Selamat Datang, {first_name}!" }
                    p { class: "hero-desc",
                        "Pantau kinerja tim TBC dan kelola data skrining secara real-time. Anda memiliki akses penuh ke laporan terbaru hari ini."
                    }
                    div { class: "toolbar",
                        if role == Role::Kader {
                            button {
                                class: "glass-button-cta",
                                r#type: "button",
                                onclick: move |_| nav.set(Screen::NewScreening),
                                UiIcon { icon: Icon::AddCircle, size: 19 }
                                span { "Mulai Skrining Baru" }
                            }
                        } else {
                            button {
                                class: "glass-button",
                                r#type: "button",
                                onclick: move |_| nav.set(Screen::Screenings),
                                UiIcon { icon: Icon::Chart, size: 19 }
                                span { "Lihat Data Skrining" }
                            }
                        }
                    }
                }

                div { class: "hero-visual",
                    div { class: "hero-blob" }
                    div { class: "glass-panel hero-float-card hero-float-top",
                        div { class: "float-head",
                            div { class: "float-icon float-icon-orange",
                                UiIcon { icon: Icon::Bell, size: 18 }
                            }
                            div {
                                h4 { class: "float-title", "Notifikasi" }
                                span { class: "float-sub", "{notif_time}" }
                            }
                        }
                        p { class: "float-body", "{notif_text}" }
                    }

                    div { class: "glass-panel hero-float-card hero-float-bottom",
                        div { class: "float-head",
                            div { class: "float-icon float-icon-red",
                                UiIcon { icon: Icon::MapPin, size: 18 }
                            }
                            div {
                                h4 { class: "float-title", "Zona Waspada" }
                                span { class: "float-sub", "Suspek Terbanyak" }
                            }
                        }
                        if let Some((kel_name, count)) = top_kelurahan {
                            p { class: "float-body", style: "font-weight:700;color:#111827;", "{kel_name}" }
                            span { style: "font-size:12px;color:#dc2626;font-weight:600;", "{count} Kasus Terindikasi" }
                        } else {
                            p { class: "float-body", "Menunggu data..." }
                        }
                    }
                }
            }
        }

        // 4 Stat Cards
        section { class: "stat-grid-4",
            for card in cards.iter() {
                button {
                    class: "glass-card stat-card stat-card-btn hover-lift",
                    r#type: "button",
                    onclick: {
                        let target = card.target;
                        move |_| nav.set(target)
                    },
                    div { class: "stat-top",
                        div {
                            p { class: "stat-label", "{card.label}" }
                            h3 { class: "stat-value", "{card.value}" }
                        }
                        div { class: "stat-icon-box",
                            UiIcon { icon: card.icon, size: 22 }
                        }
                    }
                    div { class: "stat-foot",
                        span {
                            class: match card.trend_kind {
                                "danger" => "stat-trend-danger",
                                "info" => "stat-trend-info",
                                _ => "stat-trend-ok",
                            },
                            "{card.trend}"
                        }
                        span { style: "color:#6b7280;", "{card.subtitle}" }
                    }
                }
            }
        }

        // 2-Column Charts
        section { class: "chart-grid-2",
            if role == Role::Pemda && !kelurahan_bars.is_empty() {
                div { class: "glass-card",
                    div { class: "chart-head",
                        div {
                            h3 { class: "card-title", "Persebaran per Kelurahan" }
                            p { class: "card-sub", "Proporsi suspek vs non suspek per kelurahan" }
                        }
                        div { class: "chart-icon-pill pill-emerald",
                            UiIcon { icon: Icon::MapPin, size: 19 }
                        }
                    }
                    HorizontalStackedBars {
                        rows: kelurahan_bars,
                        empty_label: "Belum ada data kelurahan.",
                    }
                }
            } else {
                div { class: "glass-card",
                    div { class: "chart-head",
                        div {
                            h3 { class: "card-title", "Tren Skrining Bulanan" }
                            p { class: "card-sub", "Total skrining 6 bulan terakhir" }
                        }
                        div { class: "chart-icon-pill pill-emerald",
                            UiIcon { icon: Icon::Chart, size: 19 }
                        }
                    }
                    MonthlyLineChart { buckets: months.clone() }
                }
            }

            div { class: "glass-card",
                div { class: "chart-head",
                    div {
                        h3 { class: "card-title", "Tren Suspek TBC" }
                        p { class: "card-sub", "Perbandingan kasus suspek vs non suspek" }
                    }
                    div { class: "chart-icon-pill pill-red",
                        UiIcon { icon: Icon::Trophy, size: 19 }
                    }
                }
                SuspectStackedChart { buckets: months }
            }
        }

        if role == Role::Kelurahan {
            section { class: "chart-grid-2",
                div { class: "glass-card",
                    div { class: "chart-head",
                        div {
                            h3 { class: "card-title", "Top Kader Skrining" }
                            p { class: "card-sub", "Kader dengan jumlah skrining terbanyak" }
                        }
                        div { class: "chart-icon-pill pill-emerald",
                            UiIcon { icon: Icon::Trophy, size: 19 }
                        }
                    }
                    HorizontalStackedBars {
                        rows: top_kader_bars,
                        empty_label: "Belum ada aktivitas kader di kelurahan ini.",
                    }
                }

                div { class: "glass-card",
                    div { class: "chart-head",
                        div {
                            h3 { class: "card-title", "Persebaran Skrining per RW / RT" }
                            p { class: "card-sub", "Pilih RW untuk melihat rincian per RT" }
                        }
                        select {
                            class: "select",
                            value: "{selected_rw}",
                            onchange: move |e| selected_rw.set(e.value()),
                            option { value: "ALL", "Semua RW" }
                            for rw in rw_options.iter() {
                                option { key: "{rw}", value: "{rw}", "RW {rw}" }
                            }
                        }
                    }
                    HorizontalStackedBars {
                        rows: rw_rt_bars,
                        empty_label: "Belum ada data skrining per RW/RT.",
                    }
                }
            }
        }

        // Recent Screenings Table Card
        section { class: "glass-card",
            div { class: "card-head",
                div {
                    h3 { class: "card-title", "Aktivitas Skrining Terbaru" }
                    p { class: "card-sub", "Laporan masuk terbaru di wilayah Anda" }
                }
                div { class: "toolbar",
                    span { class: "badge badge-emerald", "{recent_suspect_count} Suspek Terdeteksi" }
                    button {
                        class: "btn btn-sm",
                        r#type: "button",
                        onclick: move |_| nav.set(Screen::Screenings),
                        "Lihat Semua"
                        UiIcon { icon: Icon::ArrowRight, size: 14 }
                    }
                }
            }

            if recent.is_empty() {
                div { class: "empty",
                    div { class: "empty-icon",
                        UiIcon { icon: Icon::Stethoscope, size: 24 }
                    }
                    p { style: "font-weight:700;color:#374151;margin:0 0 4px;", "Belum ada aktivitas terbaru" }
                    p { style: "margin:0;font-size:13px;", "Data skrining akan muncul di sini setelah diinputkan." }
                }
            } else {
                div {
                    class: "table-scroll desktop-only-table",
                    tabindex: 0,
                    role: "region",
                    "aria-label": "Tabel aktivitas skrining terbaru",
                    table { class: "glass-table",
                        thead {
                            tr {
                                th { "Identitas Pasien" }
                                th { if role == Role::Kader { "Wilayah" } else { "Petugas Pemeriksa" } }
                                th { style: "text-align:center;", "Gejala (Ya)" }
                                th { style: "text-align:right;", "Waktu Input" }
                            }
                        }
                        tbody {
                            for s in recent.iter() {
                                {
                                    let pos = symptom_count(&s.answers);
                                    let id = s.id;
                                    let addr = s.patient_address_domisili
                                        .as_deref()
                                        .filter(|v| !v.trim().is_empty())
                                        .unwrap_or(s.patient_address.as_str());
                                    let officer = if role == Role::Kader {
                                        text_or_dash(s.patient_address_kelurahan.as_deref())
                                    } else {
                                        kader_map.get(&s.kader_id).cloned().unwrap_or_else(|| "Kader".to_string())
                                    };
                                    rsx! {
                                        tr {
                                            td {
                                                button {
                                                    class: "cell-link",
                                                    r#type: "button",
                                                    onclick: move |_| nav.set(Screen::Detail(id)),
                                                    "{s.patient_name}"
                                                }
                                                div { class: "cell-sub", "{text_or_dash(Some(addr))}" }
                                            }
                                            td {
                                                div { class: "cell-main", style: "font-weight:600;", "{officer}" }
                                                div { class: "cell-sub",
                                                    "RT {text_or_dash(s.patient_address_rt.as_deref())} / RW {text_or_dash(s.patient_address_rw.as_deref())}"
                                                }
                                            }
                                            td { style: "text-align:center;",
                                                span {
                                                    class: if pos > 0 { "count-pill count-pill-red" } else { "count-pill count-pill-green" },
                                                    "{pos}"
                                                }
                                            }
                                            td { style: "text-align:right;",
                                                div { class: "cell-main", style: "font-weight:600;", "{fmt_date_short_id(s.created_at)}" }
                                                div { class: "cell-sub", "{fmt_time_wib(s.created_at)}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "mobile-card-list",
                    for s in recent.iter() {
                        {
                            let pos = symptom_count(&s.answers);
                            let id = s.id;
                            let addr = s.patient_address_domisili
                                .as_deref()
                                .filter(|v| !v.trim().is_empty())
                                .unwrap_or(s.patient_address.as_str());
                            let officer = if role == Role::Kader {
                                text_or_dash(s.patient_address_kelurahan.as_deref())
                            } else {
                                kader_map.get(&s.kader_id).cloned().unwrap_or_else(|| "Kader".to_string())
                            };
                            rsx! {
                                button {
                                    key: "m-rec-{id}",
                                    class: "mobile-card mobile-card-tap",
                                    r#type: "button",
                                    onclick: move |_| nav.set(Screen::Detail(id)),
                                    div { class: "mobile-card-top",
                                        div { style: "min-width:0;",
                                            div { class: "cell-main", "{s.patient_name}" }
                                            div { class: "cell-sub", "{text_or_dash(Some(addr))}" }
                                        }
                                        span {
                                            class: if pos > 0 { "count-pill count-pill-red" } else { "count-pill count-pill-green" },
                                            "{pos} gejala"
                                        }
                                    }
                                    div { class: "mobile-card-foot",
                                        span { class: "cell-sub",
                                            "{officer} · RT {text_or_dash(s.patient_address_rt.as_deref())} / RW {text_or_dash(s.patient_address_rw.as_deref())}"
                                        }
                                        span { class: "cell-sub", "{fmt_date_short_id(s.created_at)} · {fmt_time_wib(s.created_at)}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Bottom CTA Glass Card
        section { class: "glass-card cta-card",
            h2 { class: "cta-card-title", "Tingkatkan Performa Layanan Kesehatan" }
            p { class: "cta-card-desc",
                "Pastikan setiap pasien mendapatkan penanganan yang tepat dan cepat. Gunakan data ini untuk pengambilan keputusan yang lebih baik."
            }
            if role == Role::Kader {
                button {
                    class: "glass-button-cta",
                    r#type: "button",
                    onclick: move |_| nav.set(Screen::NewScreening),
                    UiIcon { icon: Icon::AddCircle, size: 18 }
                    span { "Input Laporan Baru" }
                }
            } else {
                button {
                    class: "glass-button",
                    r#type: "button",
                    onclick: move |_| nav.set(Screen::Screenings),
                    UiIcon { icon: Icon::Stethoscope, size: 18 }
                    span { "Pantau Data Skrining" }
                }
            }
        }
    }
}

#[component]
fn MonthlyLineChart(buckets: Vec<MonthBucket>) -> Element {
    let w = 480.0_f64;
    let h = 210.0_f64;
    let pad_l = 32.0_f64;
    let pad_r = 22.0_f64;
    let pad_t = 24.0_f64;
    let pad_b = 34.0_f64;
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;
    let max_val = buckets.iter().map(|b| b.total).max().unwrap_or(0).max(4) as f64;
    let n = buckets.len().max(1);

    let points: Vec<(f64, f64, &MonthBucket)> = buckets
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let x = if n == 1 {
                pad_l + plot_w / 2.0
            } else {
                pad_l + (i as f64 / (n - 1) as f64) * plot_w
            };
            let y = pad_t + plot_h - ((b.total as f64 / max_val) * plot_h);
            (x, y, b)
        })
        .collect();

    let mut line_d = String::new();
    for (i, (x, y, _)) in points.iter().enumerate() {
        if i == 0 {
            line_d.push_str(&format!("M {x:.1} {y:.1}"));
        } else {
            let (px, py, _) = points[i - 1];
            let cx = (px + x) / 2.0;
            line_d.push_str(&format!(" C {cx:.1} {py:.1}, {cx:.1} {y:.1}, {x:.1} {y:.1}"));
        }
    }
    let area_d = if let (Some(first), Some(last)) = (points.first(), points.last()) {
        let base_y = pad_t + plot_h;
        format!("{line_d} L {:.1} {base_y:.1} L {:.1} {base_y:.1} Z", last.0, first.0)
    } else {
        String::new()
    };

    rsx! {
        div { class: "svg-chart-wrap",
            svg {
                view_box: "0 0 480 210",
                width: "100%",
                height: "100%",
                role: "img",
                "aria-label": "Grafik tren skrining bulanan",
                for step in 0..=4 {
                    {
                        let gy = pad_t + (step as f64 / 4.0) * plot_h;
                        let val = ((4 - step) as f64 / 4.0 * max_val).round() as usize;
                        rsx! {
                            line {
                                x1: "{pad_l}",
                                y1: "{gy:.1}",
                                x2: "{w - pad_r}",
                                y2: "{gy:.1}",
                                stroke: "rgba(15, 23, 42, 0.07)",
                                "stroke-dasharray": "4 4",
                            }
                            text {
                                x: "{pad_l - 8.0}",
                                y: "{gy + 4.0:.1}",
                                "text-anchor": "end",
                                fill: "#6b7280",
                                "font-size": "10",
                                "{val}"
                            }
                        }
                    }
                }
                if !area_d.is_empty() {
                    path { d: "{area_d}", fill: "rgba(16, 185, 129, 0.14)" }
                }
                if !line_d.is_empty() {
                    path {
                        d: "{line_d}",
                        fill: "none",
                        stroke: "#10B981",
                        "stroke-width": "3",
                        "stroke-linecap": "round",
                    }
                }
                for (x, y, b) in points.iter() {
                    circle {
                        cx: "{x:.1}",
                        cy: "{y:.1}",
                        r: "4.5",
                        fill: "#ffffff",
                        stroke: "#10B981",
                        "stroke-width": "2.5",
                    }
                    if b.total > 0 {
                        text {
                            x: "{x:.1}",
                            y: "{y - 10.0:.1}",
                            "text-anchor": "middle",
                            fill: "#059669",
                            "font-size": "11",
                            "font-weight": "700",
                            "{b.total}"
                        }
                    }
                    text {
                        x: "{x:.1}",
                        y: "{h - 10.0}",
                        "text-anchor": "middle",
                        fill: "#6b7280",
                        "font-size": "11",
                        "{b.label}"
                    }
                }
            }
        }
    }
}

#[component]
fn SuspectStackedChart(buckets: Vec<MonthBucket>) -> Element {
    let w = 480.0_f64;
    let pad_l = 32.0_f64;
    let pad_r = 16.0_f64;
    let pad_t = 18.0_f64;
    let base_y = 176.0_f64;
    let plot_h = base_y - pad_t;
    let plot_w = w - pad_l - pad_r;
    let max_val = buckets.iter().map(|b| b.total).max().unwrap_or(0).max(4) as f64;
    let n = buckets.len().max(1);
    let slot_w = plot_w / n as f64;
    let bar_w = (slot_w * 0.48).min(36.0);

    rsx! {
        div { class: "svg-chart-wrap", style: "height:190px;",
            svg {
                view_box: "0 0 480 206",
                width: "100%",
                height: "100%",
                role: "img",
                "aria-label": "Grafik perbandingan suspek dan tidak suspek",
                for step in 0..=4 {
                    {
                        let gy = pad_t + (step as f64 / 4.0) * plot_h;
                        let val = ((4 - step) as f64 / 4.0 * max_val).round() as usize;
                        rsx! {
                            line {
                                x1: "{pad_l}",
                                y1: "{gy:.1}",
                                x2: "{w - pad_r}",
                                y2: "{gy:.1}",
                                stroke: "rgba(15, 23, 42, 0.07)",
                                "stroke-dasharray": "4 4",
                            }
                            text {
                                x: "{pad_l - 8.0}",
                                y: "{gy + 4.0:.1}",
                                "text-anchor": "end",
                                fill: "#6b7280",
                                "font-size": "10",
                                "{val}"
                            }
                        }
                    }
                }
                for (i, b) in buckets.iter().enumerate() {
                    {
                        let cx = pad_l + (i as f64 + 0.5) * slot_w;
                        let x = cx - bar_w / 2.0;
                        let non_h = (b.non_suspect as f64 / max_val) * plot_h;
                        let sus_h = (b.suspect as f64 / max_val) * plot_h;
                        let non_y = base_y - non_h;
                        let sus_y = non_y - sus_h;
                        rsx! {
                            if non_h > 0.0 {
                                rect {
                                    x: "{x:.1}",
                                    y: "{non_y:.1}",
                                    width: "{bar_w:.1}",
                                    height: "{non_h:.1}",
                                    rx: if sus_h <= 0.0 { "4" } else { "0" },
                                    fill: "#10B981",
                                }
                            }
                            if sus_h > 0.0 {
                                rect {
                                    x: "{x:.1}",
                                    y: "{sus_y:.1}",
                                    width: "{bar_w:.1}",
                                    height: "{sus_h:.1}",
                                    rx: "4",
                                    fill: "#EF4444",
                                }
                            }
                            text {
                                x: "{cx:.1}",
                                y: "{base_y + 20.0}",
                                "text-anchor": "middle",
                                fill: "#6b7280",
                                "font-size": "11",
                                "{b.label}"
                            }
                        }
                    }
                }
            }
        }
        div { class: "chart-legend",
            span { class: "legend-item",
                span { class: "legend-swatch", style: "background:#EF4444;" }
                "Suspek (≥1 Ya)"
            }
            span { class: "legend-item",
                span { class: "legend-swatch", style: "background:#10B981;" }
                "Tidak Suspek"
            }
        }
    }
}

fn clean_code(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

#[component]
fn HorizontalStackedBars(
    rows: Vec<(String, usize, usize)>,
    empty_label: &'static str,
) -> Element {
    if rows.is_empty() {
        return rsx! {
            div { class: "empty", style: "padding:24px 12px;",
                p { "{empty_label}" }
            }
        };
    }

    let max_total = rows
        .iter()
        .map(|(_, sus, ok)| sus + ok)
        .max()
        .unwrap_or(1)
        .max(1);

    rsx! {
        div { class: "hbar-list",
            for (label, sus, ok) in rows {
                {
                    let total = sus + ok;
                    let sus_pct = (sus as f64 / max_total as f64) * 100.0;
                    let ok_pct = (ok as f64 / max_total as f64) * 100.0;
                    rsx! {
                        div { key: "{label}", class: "hbar-row",
                            span { class: "hbar-label", title: "{label}", "{label}" }
                            div { class: "hbar-track", title: "{label}: {sus} suspek, {ok} non suspek",
                                if sus > 0 {
                                    div { class: "hbar-fill-sus", style: "width:{sus_pct:.1}%;" }
                                }
                                if ok > 0 {
                                    div { class: "hbar-fill-ok", style: "width:{ok_pct:.1}%;" }
                                }
                            }
                            span { class: "hbar-val", "{total} ({sus}S)" }
                        }
                    }
                }
            }
        }
        div { class: "chart-legend",
            span { class: "legend-item",
                span { class: "legend-swatch", style: "background:#EF4444;" }
                "Suspek"
            }
            span { class: "legend-item",
                span { class: "legend-swatch", style: "background:#10B981;" }
                "Non Suspek"
            }
        }
    }
}

fn month_short_id(month: u32) -> &'static str {
    const LABELS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
    ];
    LABELS.get(month.saturating_sub(1) as usize).copied().unwrap_or("")
}

fn last_months(now: DateTime<Utc>) -> Vec<MonthBucket> {
    let mut out = Vec::with_capacity(6);
    for back in (0..6).rev() {
        let mut year = now.year();
        let mut month = now.month() as i32;
        for _ in 0..back {
            month -= 1;
            if month == 0 {
                month = 12;
                year -= 1;
            }
        }
        out.push(MonthBucket {
            key: format!("{year:04}-{month:02}"),
            label: month_short_id(month as u32).to_string(),
            total: 0,
            suspect: 0,
            non_suspect: 0,
        });
    }
    out
}
