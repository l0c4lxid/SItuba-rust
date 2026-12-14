use dioxus::prelude::*;
use situba_core::auth::display_phone;
use situba_core::{Profile, Role, PAGE_SIZE};
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{text_or_dash, ErrorBox, Loading};
use crate::ui::icons::{Icon, UiIcon};
use crate::ui::shell::Screen;

// ====================================================== Pemda: PartnershipList

#[component]
pub fn PartnershipList(nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let notice = ctx.notice;

    let mut query = use_signal(String::new);
    let mut page = use_signal(|| 0usize);
    let mut refresh = use_signal(|| 0u32);
    let mut busy_id = use_signal(|| None::<Uuid>);

    let data_client = ctx.client.clone();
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
    let all_profiles: Vec<Profile> = rows_opt
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .cloned()
        .unwrap_or_default();

    let puskesmas_map: BTreeMap<Uuid, String> = all_profiles
        .iter()
        .filter(|p| p.role == Role::Puskesmas)
        .map(|p| (p.id, p.name.clone()))
        .collect();

    let q = query().trim().to_lowercase();
    let kelurahans: Vec<Profile> = all_profiles
        .into_iter()
        .filter(|p| p.role == Role::Kelurahan)
        .filter(|p| {
            q.is_empty()
                || p.name.to_lowercase().contains(&q)
                || p.address.as_deref().unwrap_or("").to_lowercase().contains(&q)
                || p.organization.as_deref().unwrap_or("").to_lowercase().contains(&q)
        })
        .collect();

    let total = kelurahans.len();
    let pages = total.div_ceil(PAGE_SIZE).max(1);
    let current = page().min(pages - 1);
    let start = current * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(total);

    let approve_client = ctx.client.clone();
    let approve_token = token.clone();
    let quick_approve = move |kel_id: Uuid, pusk_id: Uuid, kel_name: String, pusk_name: String| {
        if busy_id().is_some() {
            return;
        }
        busy_id.set(Some(kel_id));
        let client = approve_client.clone();
        let token = approve_token.clone();
        let mut notice = notice;
        spawn(async move {
            match client.approve_partnership(&token, kel_id, pusk_id).await {
                Ok(_) => {
                    notice.set(Some(format!(
                        "Berhasil menghubungkan {kel_name} dengan {pusk_name}."
                    )));
                    refresh.set(refresh() + 1);
                }
                Err(err) => notice.set(Some(err.user_message())),
            }
            busy_id.set(None);
        });
    };

    rsx! {
        div { class: "glass-card",
            div { class: "card-head",
                div {
                    h3 { class: "card-title", "Kemitraan Wilayah" }
                    p { class: "card-sub", "Kelola hubungan kerja antara Kelurahan dan Puskesmas ({total} kelurahan)" }
                }
                div { class: "search-wrap",
                    span { class: "search-icon", UiIcon { icon: Icon::Search, size: 16 } }
                    input {
                        placeholder: "Cari kelurahan atau alamat…",
                        value: "{query}",
                        oninput: move |e| {
                            query.set(e.value());
                            page.set(0);
                        },
                    }
                }
            }

            match rows_opt {
                None => rsx! { Loading {} },
                Some(Err(message)) => rsx! { ErrorBox { message } },
                Some(Ok(_)) => rsx! {
                    if total == 0 {
                        div { class: "empty",
                            div { class: "empty-icon", UiIcon { icon: Icon::GitMerge, size: 24 } }
                            "Tidak ada data kelurahan."
                        }
                    } else {
                        div {
                            class: "table-scroll desktop-only-table",
                            tabindex: 0,
                            role: "region",
                            "aria-label": "Tabel kemitraan kelurahan dan puskesmas",
                            table { class: "glass-table",
                                thead {
                                    tr {
                                        th { style: "text-align:center;width:54px;", "#" }
                                        th { "Kelurahan" }
                                        th { "Puskesmas Induk" }
                                        th { "Permintaan Pending" }
                                        th { style: "text-align:center;", "Aksi" }
                                    }
                                }
                                tbody {
                                    for (idx, kel) in kelurahans[start..end].iter().enumerate() {
                                        {
                                            let row_no = start + idx + 1;
                                            let kel_id = kel.id;
                                            let sup_name = kel.supervisor_id.and_then(|id| puskesmas_map.get(&id).cloned());
                                            let pending_info = kel.pending_supervisor_id.and_then(|pid| {
                                                puskesmas_map.get(&pid).map(|pname| (pid, pname.clone()))
                                            });
                                            let kel_name_for_approve = kel.name.clone();
                                            let is_busy = busy_id() == Some(kel_id);
                                            rsx! {
                                                tr {
                                                    td { style: "text-align:center;font-weight:700;color:#6b7280;", "{row_no}" }
                                                    td {
                                                        div { class: "cell-main", "{kel.name}" }
                                                        div { class: "cell-sub", "{text_or_dash(kel.address.as_deref())}" }
                                                    }
                                                    td {
                                                        if let Some(sname) = sup_name {
                                                            span { class: "badge badge-info", "{sname}" }
                                                        } else {
                                                            span { class: "hint", style: "font-style:italic;", "Belum terhubung" }
                                                        }
                                                    }
                                                    td {
                                                        if let Some((_, ref pname)) = pending_info {
                                                            span { class: "badge badge-warn", "Dari: {pname}" }
                                                        } else {
                                                            span { class: "hint", "-" }
                                                        }
                                                    }
                                                    td {
                                                        div { class: "row-actions", style: "justify-content:center;",
                                                            if let Some((pid, pname)) = pending_info {
                                                                button {
                                                                    class: "btn btn-sm btn-primary",
                                                                    r#type: "button",
                                                                    title: "Setujui Permintaan",
                                                                    disabled: is_busy,
                                                                    onclick: {
                                                                        let mut approve = quick_approve.clone();
                                                                        let kname = kel_name_for_approve.clone();
                                                                        move |_| approve(kel_id, pid, kname.clone(), pname.clone())
                                                                    },
                                                                    UiIcon { icon: Icon::Check, size: 14 }
                                                                    span { "Setujui" }
                                                                }
                                                            }
                                                            button {
                                                                class: "glass-button btn-sm",
                                                                r#type: "button",
                                                                onclick: move |_| nav.set(Screen::PartnershipEdit(kel_id)),
                                                                UiIcon { icon: Icon::GitMerge, size: 14 }
                                                                span { "Atur" }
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
                            for (idx, kel) in kelurahans[start..end].iter().enumerate() {
                                {
                                    let row_no = start + idx + 1;
                                    let kel_id = kel.id;
                                    let sup_name = kel.supervisor_id.and_then(|id| puskesmas_map.get(&id).cloned());
                                    let pending_info = kel.pending_supervisor_id.and_then(|pid| {
                                        puskesmas_map.get(&pid).map(|pname| (pid, pname.clone()))
                                    });
                                    let kel_name_for_approve = kel.name.clone();
                                    let is_busy = busy_id() == Some(kel_id);
                                    rsx! {
                                        div { key: "m-part-{kel_id}", class: "mobile-card",
                                            div { class: "mobile-card-top",
                                                div { style: "min-width:0;",
                                                    div { class: "cell-main", "#{row_no} · {kel.name}" }
                                                    div { class: "cell-sub", "{text_or_dash(kel.address.as_deref())}" }
                                                }
                                                if let Some(sname) = sup_name {
                                                    span { class: "badge badge-info", "{sname}" }
                                                } else {
                                                    span { class: "badge badge-warn", "Belum bermitra" }
                                                }
                                            }
                                            if let Some((_, ref pname)) = pending_info {
                                                div { class: "mobile-card-meta",
                                                    span { class: "badge badge-warn", "Permintaan dari: {pname}" }
                                                }
                                            }
                                            div { class: "mobile-card-foot",
                                                span { class: "cell-sub", "{kel.organization.as_deref().unwrap_or(\"Kelurahan\")}" }
                                                div { class: "row-actions",
                                                    if let Some((pid, pname)) = pending_info {
                                                        button {
                                                            class: "btn btn-sm btn-primary",
                                                            r#type: "button",
                                                            disabled: is_busy,
                                                            onclick: {
                                                                let mut approve = quick_approve.clone();
                                                                let kname = kel_name_for_approve.clone();
                                                                move |_| approve(kel_id, pid, kname.clone(), pname.clone())
                                                            },
                                                            UiIcon { icon: Icon::Check, size: 14 }
                                                            span { "Setujui" }
                                                        }
                                                    }
                                                    button {
                                                        class: "glass-button btn-sm",
                                                        r#type: "button",
                                                        onclick: move |_| nav.set(Screen::PartnershipEdit(kel_id)),
                                                        UiIcon { icon: Icon::GitMerge, size: 14 }
                                                        span { "Atur" }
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
                                " kelurahan"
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

// ====================================================== Pemda: PartnershipEdit

#[component]
pub fn PartnershipEdit(kelurahan_id: Uuid, nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let notice = ctx.notice;

    let mut refresh = use_signal(|| 0u32);
    let mut selected_puskesmas = use_signal(String::new);
    let mut pusk_filter = use_signal(String::new);
    let mut confirm_detach = use_signal(|| false);
    let mut busy = use_signal(|| false);

    let data_client = ctx.client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let _ = refresh();
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            let kel = client
                .profile(&token, kelurahan_id)
                .await
                .map_err(|e| e.user_message())?;
            let pusk_list = client
                .puskesmas_list(&token)
                .await
                .map_err(|e| e.user_message())?;
            if let Some(ref k) = kel {
                if selected_puskesmas().is_empty() {
                    if let Some(sup) = k.supervisor_id {
                        selected_puskesmas.set(sup.to_string());
                    }
                }
            }
            Ok::<(Option<Profile>, Vec<Profile>), String>((kel, pusk_list))
        }
    });

    rsx! {
        div { style: "margin-bottom:18px;display:flex;align-items:center;gap:12px;",
            button {
                class: "btn",
                r#type: "button",
                onclick: move |_| nav.set(Screen::Partnerships),
                UiIcon { icon: Icon::ArrowLeft, size: 17 }
                span { "Kembali" }
            }
            div {
                h3 { class: "card-title", "Pengaturan Kemitraan" }
                p { class: "card-sub", "Menghubungkan Kelurahan dengan Puskesmas Induk" }
            }
        }

        match data.cloned() {
            None => rsx! { Loading {} },
            Some(Err(message)) => rsx! { ErrorBox { message } },
            Some(Ok((None, _))) => rsx! {
                div { class: "glass-card empty", "Kelurahan tidak ditemukan." }
            },
            Some(Ok((Some(kel), pusk_list))) => {
                let current_sup = kel.supervisor_id.and_then(|sid| pusk_list.iter().find(|p| p.id == sid).cloned());
                let pending_sup = kel
                    .pending_supervisor_id
                    .filter(|pid| Some(*pid) != kel.supervisor_id)
                    .and_then(|pid| pusk_list.iter().find(|p| p.id == pid).cloned());

                let fq = pusk_filter().trim().to_lowercase();
                let filtered_pusk: Vec<Profile> = pusk_list
                    .iter()
                    .filter(|p| fq.is_empty() || p.name.to_lowercase().contains(&fq))
                    .cloned()
                    .collect();

                let save_client = ctx.client.clone();
                let save_token = token.clone();
                let kel_name_save = kel.name.clone();
                let pusk_list_save = pusk_list.clone();
                let on_save = move |evt: FormEvent| {
                    evt.prevent_default();
                    if busy() {
                        return;
                    }
                    let mut notice = notice;
                    let Ok(pid) = Uuid::parse_str(selected_puskesmas().trim()) else {
                        notice.set(Some("Pilih Puskesmas terlebih dahulu.".into()));
                        return;
                    };
                    let pname = pusk_list_save
                        .iter()
                        .find(|p| p.id == pid)
                        .map(|p| p.name.clone())
                        .unwrap_or_else(|| "Puskesmas".into());
                    busy.set(true);
                    let client = save_client.clone();
                    let token = save_token.clone();
                    let kname = kel_name_save.clone();
                    spawn(async move {
                        match client.approve_partnership(&token, kelurahan_id, pid).await {
                            Ok(_) => {
                                notice.set(Some(format!("Berhasil menghubungkan {kname} dengan {pname}.")));
                                refresh.set(refresh() + 1);
                            }
                            Err(err) => notice.set(Some(err.user_message())),
                        }
                        busy.set(false);
                    });
                };

                let detach_client = ctx.client.clone();
                let detach_token = token.clone();
                let kel_name_detach = kel.name.clone();
                let do_detach = move |_| {
                    if busy() {
                        return;
                    }
                    busy.set(true);
                    let client = detach_client.clone();
                    let token = detach_token.clone();
                    let mut notice = notice;
                    let kname = kel_name_detach.clone();
                    spawn(async move {
                        match client.detach_partnership(&token, kelurahan_id).await {
                            Ok(_) => {
                                selected_puskesmas.set(String::new());
                                confirm_detach.set(false);
                                notice.set(Some(format!("Berhasil melepas kemitraan {kname}.")));
                                refresh.set(refresh() + 1);
                            }
                            Err(err) => notice.set(Some(err.user_message())),
                        }
                        busy.set(false);
                    });
                };

                rsx! {
                    div { class: "form-grid",
                        // Left 4 cols
                        div { class: "span-4", style: "display:flex;flex-direction:column;gap:20px;",
                            div { class: "glass-card",
                                h4 { class: "card-title", style: "display:flex;align-items:center;gap:8px;margin-bottom:16px;",
                                    span { style: "color:#10B981;", UiIcon { icon: Icon::Community, size: 19 } }
                                    "Detail Wilayah"
                                }
                                div { style: "display:flex;flex-direction:column;gap:14px;",
                                    div {
                                        p { class: "info-label", "Nama Kelurahan" }
                                        p { class: "info-value", "{kel.name}" }
                                    }
                                    div {
                                        p { class: "info-label", "Alamat Kantor" }
                                        p { style: "margin:0;color:#4b5563;font-size:13.5px;", "{text_or_dash(kel.address.as_deref())}" }
                                    }
                                    div {
                                        p { class: "info-label", "Organisasi / Kode" }
                                        p { style: "margin:0;color:#4b5563;font-size:13.5px;", "{text_or_dash(kel.organization.as_deref())}" }
                                    }
                                }
                            }

                            div { class: "glass-card",
                                h4 { class: "card-title", style: "display:flex;align-items:center;gap:8px;margin-bottom:16px;",
                                    span { style: "color:#10B981;", UiIcon { icon: Icon::Link, size: 19 } }
                                    "Status Kemitraan"
                                }
                                if let Some(sup) = current_sup.clone() {
                                    div { class: "alert alert-info", style: "flex-direction:column;align-items:center;text-align:center;margin-bottom:0;padding:20px;",
                                        div { class: "benefit-icon pill-emerald", style: "margin-bottom:6px;",
                                            UiIcon { icon: Icon::CheckDouble, size: 22 }
                                        }
                                        strong { style: "color:#166534;text-transform:uppercase;font-size:13px;", "Terhubung" }
                                        span { style: "font-size:13px;color:#15803d;", "{sup.name}" }
                                    }
                                } else {
                                    div { class: "mini-stat mini-glass", style: "text-align:center;padding:20px;",
                                        div { class: "empty-icon", UiIcon { icon: Icon::Unlink, size: 22 } }
                                        strong { style: "display:block;font-size:13px;color:#4b5563;text-transform:uppercase;", "Belum Terhubung" }
                                        span { class: "hint", "Kelurahan ini belum memiliki puskesmas induk." }
                                    }
                                }
                            }
                        }

                        // Right 8 cols
                        div { class: "span-8", style: "display:flex;flex-direction:column;gap:20px;",
                            if let Some(pend) = pending_sup {
                                {
                                    let pid = pend.id;
                                    let pname = pend.name.clone();
                                    let kname = kel.name.clone();
                                    let app_client = ctx.client.clone();
                                    let app_token = token.clone();
                                    rsx! {
                                        div { class: "alert alert-warn", style: "justify-content:space-between;align-items:center;margin-bottom:0;flex-wrap:wrap;",
                                            div { style: "display:flex;align-items:flex-start;gap:10px;",
                                                UiIcon { icon: Icon::Alert, size: 20 }
                                                div {
                                                    strong { style: "display:block;font-size:14px;", "Permintaan Masuk" }
                                                    span { style: "font-size:13px;",
                                                        strong { "{pname}" }
                                                        " diajukan sebagai puskesmas induk."
                                                    }
                                                }
                                            }
                                            button {
                                                class: "glass-button-cta btn-sm",
                                                r#type: "button",
                                                disabled: busy(),
                                                onclick: move |_| {
                                                    busy.set(true);
                                                    let client = app_client.clone();
                                                    let token = app_token.clone();
                                                    let mut notice = notice;
                                                    let pname = pname.clone();
                                                    let kname = kname.clone();
                                                    spawn(async move {
                                                        match client.approve_partnership(&token, kelurahan_id, pid).await {
                                                            Ok(_) => {
                                                                selected_puskesmas.set(pid.to_string());
                                                                notice.set(Some(format!("Berhasil menghubungkan {kname} dengan {pname}.")));
                                                                refresh.set(refresh() + 1);
                                                            }
                                                            Err(err) => notice.set(Some(err.user_message())),
                                                        }
                                                        busy.set(false);
                                                    });
                                                },
                                                UiIcon { icon: Icon::Check, size: 15 }
                                                span { "Setujui" }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "glass-card",
                                div { class: "card-head",
                                    h4 { class: "card-title", "Atur Puskesmas Induk" }
                                }
                                form { onsubmit: on_save,
                                    div { class: "field", style: "margin-bottom:14px;",
                                        label { "Cari Puskesmas" }
                                        input {
                                            placeholder: "Ketik nama puskesmas untuk memfilter…",
                                            value: "{pusk_filter}",
                                            oninput: move |e| pusk_filter.set(e.value()),
                                        }
                                    }
                                    div { class: "field", style: "margin-bottom:12px;",
                                        label { "Pilih Puskesmas" }
                                        select {
                                            value: "{selected_puskesmas}",
                                            onchange: move |e| selected_puskesmas.set(e.value()),
                                            option { value: "", "-- Pilih Puskesmas --" }
                                            for p in filtered_pusk.iter() {
                                                option {
                                                    value: "{p.id}",
                                                    selected: p.id.to_string() == selected_puskesmas(),
                                                    "{p.name}"
                                                }
                                            }
                                        }
                                        span { class: "hint",
                                            "Memilih puskesmas akan memberikan akses penuh puskesmas tersebut terhadap data kelurahan ini."
                                        }
                                    }
                                    div { class: "toolbar", style: "justify-content:flex-end;margin-top:16px;",
                                        button {
                                            class: "glass-button",
                                            r#type: "submit",
                                            disabled: busy(),
                                            UiIcon { icon: Icon::Save, size: 16 }
                                            span { if busy() { "Menyimpan…" } else { "Simpan Perubahan" } }
                                        }
                                    }
                                }

                                if current_sup.is_some() {
                                    hr { class: "divider" }
                                    h5 { style: "margin:0 0 6px;color:#dc2626;font-size:14px;font-weight:700;", "Zona Bahaya" }
                                    p { class: "hint", style: "margin:0 0 12px;",
                                        "Melepaskan kemitraan akan memutus akses data puskesmas saat ini."
                                    }
                                    if confirm_detach() {
                                        div { class: "alert alert-error", style: "justify-content:space-between;align-items:center;",
                                            span { "Lepas kemitraan saat ini?" }
                                            div { class: "toolbar",
                                                button {
                                                    class: "btn btn-sm btn-danger",
                                                    r#type: "button",
                                                    disabled: busy(),
                                                    onclick: do_detach,
                                                    "Ya, Lepas"
                                                }
                                                button {
                                                    class: "btn btn-sm",
                                                    r#type: "button",
                                                    onclick: move |_| confirm_detach.set(false),
                                                    "Batal"
                                                }
                                            }
                                        }
                                    } else {
                                        button {
                                            class: "btn btn-danger",
                                            r#type: "button",
                                            onclick: move |_| confirm_detach.set(true),
                                            UiIcon { icon: Icon::Unlink, size: 16 }
                                            span { "Lepas Kemitraan Saat Ini" }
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

// ====================================================== Kelurahan: Puskesmas Mitra

#[component]
pub fn KelurahanPuskesmasMitra() -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let notice = ctx.notice;
    let my_profile = ctx.profile.cloned();
    let my_id = my_profile.as_ref().map(|p| p.id).unwrap_or_default();

    let mut query = use_signal(String::new);
    let mut refresh = use_signal(|| 0u32);
    let mut busy = use_signal(|| false);
    let mut confirm_detach_id = use_signal(|| None::<Uuid>);

    let data_client = ctx.client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let _ = refresh();
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            let me = client
                .profile(&token, my_id)
                .await
                .map_err(|e| e.user_message())?;
            let list = client
                .puskesmas_list(&token)
                .await
                .map_err(|e| e.user_message())?;
            Ok::<(Option<Profile>, Vec<Profile>), String>((me, list))
        }
    });

    rsx! {
        div { class: "glass-card",
            div { class: "card-head",
                div {
                    h3 { class: "card-title", "Puskesmas Mitra" }
                    p { class: "card-sub",
                        "Pilih puskesmas induk jika belum terhubung. Hubungan aktif ditandai pada tabel."
                    }
                }
                div { class: "search-wrap",
                    span { class: "search-icon", UiIcon { icon: Icon::Search, size: 16 } }
                    input {
                        placeholder: "Cari nama atau alamat puskesmas…",
                        value: "{query}",
                        oninput: move |e| query.set(e.value()),
                    }
                }
            }

            match data.cloned() {
                None => rsx! { Loading {} },
                Some(Err(message)) => rsx! { ErrorBox { message } },
                Some(Ok((me_opt, list))) => {
                    let me = me_opt.or(my_profile);
                    let current_sup_id = me.as_ref().and_then(|p| p.supervisor_id);
                    let pending_sup_id = me.as_ref().and_then(|p| p.pending_supervisor_id);
                    let q = query().trim().to_lowercase();

                    let rows: Vec<Profile> = list
                        .into_iter()
                        .filter(|p| current_sup_id.map(|id| p.id == id).unwrap_or(true))
                        .filter(|p| {
                            q.is_empty()
                                || p.name.to_lowercase().contains(&q)
                                || p.address.as_deref().unwrap_or("").to_lowercase().contains(&q)
                                || p.organization.as_deref().unwrap_or("").to_lowercase().contains(&q)
                        })
                        .collect();

                    let req_client = ctx.client.clone();
                    let req_token = token.clone();
                    let req_ctx = ctx.clone();
                    let do_request = move |pusk_id: Uuid| {
                        if busy() {
                            return;
                        }
                        busy.set(true);
                        let client = req_client.clone();
                        let token = req_token.clone();
                        let ctx_up = req_ctx.clone();
                        let mut notice = notice;
                        spawn(async move {
                            match client.request_puskesmas_partnership(&token, my_id, pusk_id).await {
                                Ok(updated) => {
                                    ctx_up.set_profile(updated);
                                    notice.set(Some("Permintaan puskesmas induk dikirim. Menunggu persetujuan puskesmas.".into()));
                                    refresh.set(refresh() + 1);
                                }
                                Err(err) => notice.set(Some(err.user_message())),
                            }
                            busy.set(false);
                        });
                    };

                    let det_client = ctx.client.clone();
                    let det_token = token.clone();
                    let det_ctx = ctx.clone();
                    let do_detach = move |_| {
                        if busy() {
                            return;
                        }
                        busy.set(true);
                        let client = det_client.clone();
                        let token = det_token.clone();
                        let ctx_up = det_ctx.clone();
                        let mut notice = notice;
                        spawn(async move {
                            match client.detach_partnership(&token, my_id).await {
                                Ok(updated) => {
                                    ctx_up.set_profile(updated);
                                    confirm_detach_id.set(None);
                                    notice.set(Some("Puskesmas mitra dilepas. Silakan ajukan mitra baru.".into()));
                                    refresh.set(refresh() + 1);
                                }
                                Err(err) => notice.set(Some(err.user_message())),
                            }
                            busy.set(false);
                        });
                    };

                    rsx! {
                        if confirm_detach_id().is_some() {
                            div { class: "alert alert-error", style: "justify-content:space-between;align-items:center;",
                                span { "Lepas kemitraan dengan puskesmas induk saat ini?" }
                                div { class: "toolbar",
                                    button {
                                        class: "btn btn-sm btn-danger",
                                        r#type: "button",
                                        disabled: busy(),
                                        onclick: do_detach,
                                        "Ya, Lepas"
                                    }
                                    button {
                                        class: "btn btn-sm",
                                        r#type: "button",
                                        onclick: move |_| confirm_detach_id.set(None),
                                        "Batal"
                                    }
                                }
                            }
                        }

                        if rows.is_empty() {
                            div { class: "empty",
                                div { class: "empty-icon", UiIcon { icon: Icon::Hospital, size: 24 } }
                                "Belum ada puskesmas mitra tersedia."
                            }
                        } else {
                            div {
                                class: "table-scroll",
                                tabindex: 0,
                                role: "region",
                                "aria-label": "Daftar puskesmas mitra",
                                table { class: "glass-table",
                                    thead {
                                        tr {
                                            th { style: "text-align:center;width:54px;", "#" }
                                            th { "Nama Puskesmas" }
                                            th { "Kontak" }
                                            th { "Alamat" }
                                            th { "Status" }
                                            th { style: "text-align:center;", "Aksi" }
                                        }
                                    }
                                    tbody {
                                        for (idx, p) in rows.iter().enumerate() {
                                            {
                                                let pid = p.id;
                                                let is_active = current_sup_id == Some(pid);
                                                let is_pending = pending_sup_id == Some(pid);
                                                rsx! {
                                                    tr {
                                                        td { style: "text-align:center;font-weight:700;color:#6b7280;", "{idx + 1}" }
                                                        td {
                                                            div { class: "cell-main", "{p.name}" }
                                                            div { class: "cell-sub", "{text_or_dash(p.organization.as_deref())}" }
                                                        }
                                                        td { "HP Admin: {display_phone(&p.phone)}" }
                                                        td { "{text_or_dash(p.address.as_deref())}" }
                                                        td {
                                                            if is_active {
                                                                span { class: "badge badge-ok", "Mitra aktif" }
                                                            } else if is_pending {
                                                                span { class: "badge badge-warn", "Menunggu persetujuan" }
                                                            } else {
                                                                span { class: "badge badge-info", "Belum terhubung" }
                                                            }
                                                        }
                                                        td { style: "text-align:center;",
                                                            if is_active {
                                                                button {
                                                                    class: "btn btn-sm btn-danger",
                                                                    r#type: "button",
                                                                    disabled: busy(),
                                                                    onclick: move |_| confirm_detach_id.set(Some(pid)),
                                                                    "Lepas mitra"
                                                                }
                                                            } else if is_pending {
                                                                span { class: "hint", style: "font-style:italic;", "Menunggu…" }
                                                            } else {
                                                                button {
                                                                    class: "btn btn-sm btn-primary",
                                                                    r#type: "button",
                                                                    disabled: busy() || current_sup_id.is_some(),
                                                                    onclick: {
                                                                        let mut req = do_request.clone();
                                                                        move |_| req(pid)
                                                                    },
                                                                    "Ajukan sebagai induk"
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
        }
    }
}
