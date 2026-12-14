use dioxus::prelude::*;
use situba_core::{Material, MaterialInput, Role, BUCKET_MATERIALS};
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{
    open_url, pick_file, sanitize_filename, ErrorBox, Loading, PickedFile,
};
use crate::ui::icons::{Icon, UiIcon};

const MAX_MATERIAL_BYTES: usize = 50 * 1024 * 1024;

#[component]
pub fn Materials() -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let is_pemda = ctx.profile.cloned().map(|p| p.role) == Some(Role::Pemda);
    let notice = ctx.notice;

    let mut refresh = use_signal(|| 0u32);
    let mut title = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut kind = use_signal(|| "download".to_string());
    let mut sort_order = use_signal(|| "10".to_string());
    let mut picked = use_signal(|| None::<PickedFile>);
    let mut form_error = use_signal(|| None::<String>);
    let mut uploading = use_signal(|| false);
    let mut deleting_id = use_signal(|| None::<Uuid>);

    let mut current_page = use_signal(|| 0usize);
    let mut zoom_pct = use_signal(|| 100u32);
    let mut fullscreen = use_signal(|| false);
    let mut spread_mode = use_signal(|| !cfg!(target_os = "android"));
    let mut flip_dir = use_signal(|| "");
    let mut flip_seq = use_signal(|| 0u64);
    let mut swipe_start_x = use_signal(|| None::<f64>);

    let data_client = ctx.client.clone();
    let data_token = token.clone();
    let data = use_resource(move || {
        let _ = refresh();
        let client = data_client.clone();
        let token = data_token.clone();
        async move {
            client
                .materials(&token)
                .await
                .map_err(|e| e.user_message())
        }
    });

    let choose_file = move |_| {
        form_error.set(None);
        spawn(async move {
            match pick_file(
                "Pilih berkas materi (PDF atau gambar)",
                "PDF & Gambar",
                &["pdf", "png", "jpg", "jpeg", "webp"],
            )
            .await
            {
                Ok(Some(file)) => {
                    if file.bytes.len() > MAX_MATERIAL_BYTES {
                        form_error.set(Some("Ukuran berkas maksimal 50 MB.".into()));
                        return;
                    }
                    if title().trim().is_empty() {
                        let stem = file
                            .name
                            .rsplit_once('.')
                            .map(|(s, _)| s)
                            .unwrap_or(&file.name);
                        title.set(stem.to_string());
                    }
                    picked.set(Some(file));
                }
                Ok(None) => {}
                Err(err) => form_error.set(Some(err)),
            }
        });
    };

    let upload_client = ctx.client.clone();
    let upload_token = token.clone();
    let submit_upload = move |evt: FormEvent| {
        evt.prevent_default();
        if uploading() {
            return;
        }
        form_error.set(None);

        let clean_title = title().trim().to_string();
        if clean_title.len() < 2 {
            form_error.set(Some("Judul materi wajib diisi.".into()));
            return;
        }
        let Some(file) = picked() else {
            form_error.set(Some("Pilih berkas PDF atau gambar terlebih dahulu.".into()));
            return;
        };
        if kind() == "page" && file.mime == "application/pdf" {
            form_error.set(Some(
                "Halaman lembar balik harus berupa gambar (PNG/JPG/WEBP).".into(),
            ));
            return;
        }
        let order_val: i32 = sort_order().trim().parse().unwrap_or(0);
        let desc = {
            let trimmed = description().trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        };
        let selected_kind = kind();

        uploading.set(true);
        let client = upload_client.clone();
        let token = upload_token.clone();
        let mut notice = notice;
        spawn(async move {
            let path = format!("{}-{}", Uuid::new_v4(), sanitize_filename(&file.name));
            match client
                .upload_object(&token, BUCKET_MATERIALS, &path, file.bytes, &file.mime, false)
                .await
            {
                Ok(stored_path) => {
                    let url = client.public_object_url(BUCKET_MATERIALS, &stored_path);
                    let input = MaterialInput {
                        title: clean_title,
                        description: desc,
                        url,
                        kind: selected_kind,
                        sort_order: order_val,
                        storage_path: Some(stored_path.clone()),
                    };
                    match client.create_material(&token, &input).await {
                        Ok(created) => {
                            notice.set(Some(format!(
                                "Materi \"{}\" berhasil diunggah ke Supabase Storage.",
                                created.title
                            )));
                            title.set(String::new());
                            description.set(String::new());
                            picked.set(None);
                            refresh.set(refresh() + 1);
                        }
                        Err(err) => {
                            let _ = client
                                .delete_object(&token, BUCKET_MATERIALS, &stored_path)
                                .await;
                            form_error.set(Some(err.user_message()));
                        }
                    }
                }
                Err(err) => {
                    form_error.set(Some(err.user_message()));
                }
            }
            uploading.set(false);
        });
    };

    let del_client = ctx.client.clone();
    let del_token = token.clone();
    let delete_item = move |id: Uuid, storage_path: Option<String>, item_title: String| {
        if deleting_id().is_some() {
            return;
        }
        deleting_id.set(Some(id));
        let client = del_client.clone();
        let token = del_token.clone();
        let mut notice = notice;
        spawn(async move {
            match client.delete_material(&token, id).await {
                Ok(()) => {
                    if let Some(path) = storage_path.filter(|p| !p.trim().is_empty()) {
                        let _ = client.delete_object(&token, BUCKET_MATERIALS, &path).await;
                    }
                    notice.set(Some(format!("Materi \"{item_title}\" telah dihapus.")));
                    refresh.set(refresh() + 1);
                }
                Err(err) => {
                    notice.set(Some(err.user_message()));
                }
            }
            deleting_id.set(None);
        });
    };

    let mut notice_copy = notice;
    let copy_url = move |url: String| {
        spawn(async move {
            let js = format!(
                "navigator.clipboard.writeText({})",
                serde_json::to_string(&url).unwrap_or_else(|_| "\"\"".into())
            );
            match document::eval(&js).await {
                Ok(_) => notice_copy.set(Some("Tautan materi berhasil disalin ke clipboard.".into())),
                Err(_) => notice_copy.set(Some(format!("Tautan materi: {url}"))),
            }
        });
    };

    let mut notice_open = notice;
    let try_open = move |url: String| {
        if let Err(err) = open_url(&url) {
            notice_open.set(Some(err));
        }
    };

    rsx! {
        // Header card matching kader/materi.blade.php
        div { class: "glass-card", style: "margin-bottom:20px;",
            div { class: "toolbar", style: "justify-content:space-between;",
                div {
                    h3 { class: "card-title", style: "display:flex;align-items:center;gap:8px;",
                        span { style: "color:#10B981;display:inline-flex;", UiIcon { icon: Icon::BookOpen, size: 22 } }
                        span { "Buku Panduan Kader" }
                    }
                    p { class: "card-sub",
                        "Klik tepi buku, tombol panah, atau geser (swipe) untuk membalik halaman lembar balik."
                    }
                }
                if matches!(data.cloned(), Some(Ok(ref items)) if items.iter().any(|m| m.kind == "page")) {
                    button {
                        class: "btn btn-dark",
                        r#type: "button",
                        onclick: move |_| fullscreen.set(!fullscreen()),
                        UiIcon { icon: Icon::BookOpen, size: 16 }
                        span { if fullscreen() { "Keluar Layar Penuh" } else { "Layar Penuh" } }
                    }
                }
            }
        }

        if is_pemda {
            form { class: "glass-card", style: "margin-bottom:20px;", onsubmit: submit_upload,
                div { class: "card-head",
                    div {
                        h3 { class: "card-title", "Unggah Materi ke Supabase Storage" }
                        p { class: "card-sub", "Tambahkan berkas PDF atau gambar lembar balik untuk kader" }
                    }
                }

                if let Some(msg) = form_error() {
                    div { class: "alert alert-error",
                        UiIcon { icon: Icon::Alert, size: 17 }
                        span { "{msg}" }
                    }
                }

                div { class: "form-grid",
                    div { class: "field span-6",
                        label { "Judul materi" }
                        input {
                            placeholder: "Contoh: Lembar Balik TBC 2026",
                            value: "{title}",
                            oninput: move |e| title.set(e.value()),
                        }
                    }
                    div { class: "field span-3",
                        label { "Jenis" }
                        select {
                            value: "{kind}",
                            onchange: move |e| kind.set(e.value()),
                            option { value: "download", "Berkas Unduhan (PDF/Gambar)" }
                            option { value: "page", "Halaman Lembar Balik (Gambar)" }
                        }
                    }
                    div { class: "field span-3",
                        label { "Urutan" }
                        input {
                            r#type: "number",
                            value: "{sort_order}",
                            oninput: move |e| sort_order.set(e.value()),
                        }
                    }
                    div { class: "field span-12",
                        label { "Deskripsi (opsional)" }
                        input {
                            placeholder: "Ringkasan isi materi penyuluhan",
                            value: "{description}",
                            oninput: move |e| description.set(e.value()),
                        }
                    }
                    div { class: "field span-12",
                        label { "Berkas (maksimal 50 MB)" }
                        div { class: "toolbar",
                            button {
                                class: "btn",
                                r#type: "button",
                                onclick: choose_file,
                                UiIcon { icon: Icon::Upload, size: 16 }
                                span { "Pilih Berkas (PDF / Gambar)" }
                            }
                            if let Some(file) = picked() {
                                span { class: "hint",
                                    "{file.name} ({file.bytes.len() / 1024} KB)"
                                }
                                button {
                                    class: "btn btn-sm",
                                    r#type: "button",
                                    onclick: move |_| picked.set(None),
                                    "Batal pilih"
                                }
                            } else {
                                span { class: "hint", "Belum ada berkas dipilih." }
                            }
                        }
                    }
                }

                div { class: "toolbar", style: "justify-content:flex-end;margin-top:16px;",
                    button {
                        class: "glass-button",
                        r#type: "submit",
                        disabled: uploading(),
                        UiIcon { icon: Icon::Upload, size: 16 }
                        span { if uploading() { "Mengunggah…" } else { "Unggah Materi" } }
                    }
                }
            }
        }

        match data.cloned() {
            None => rsx! { Loading {} },
            Some(Err(message)) => rsx! { ErrorBox { message } },
            Some(Ok(items)) => {
                let downloads: Vec<&Material> = items.iter().filter(|m| m.kind != "page").collect();
                let pages: Vec<&Material> = items.iter().filter(|m| m.kind == "page").collect();
                let page_count = pages.len();
                let active_idx = if page_count == 0 { 0 } else { current_page().min(page_count - 1) };
                let is_spread = spread_mode() && page_count > 1;
                let (left_idx, right_idx) = spread_pair(active_idx, page_count, is_spread);
                let has_prev = left_idx > 0;
                let has_next = right_idx.unwrap_or(left_idx) + 1 < page_count;

                let page_badge = match right_idx {
                    Some(r) => format!("Hal. {}–{} / {page_count}", left_idx + 1, r + 1),
                    None => format!("Hal. {} / {page_count}", left_idx + 1),
                };
                let frame_anim_class = match flip_dir() {
                    "next" => "flip-anim-next",
                    "prev" => "flip-anim-prev",
                    _ => "",
                };
                let scale_factor = zoom_pct() as f64 / 100.0;
                let stage_class = if fullscreen() {
                    "flip-stage is-fullscreen"
                } else {
                    "flip-stage"
                };
                let frame_class = if right_idx.is_some() {
                    format!("flip-book-frame is-spread {frame_anim_class}")
                } else {
                    format!("flip-book-frame {frame_anim_class}")
                };

                rsx! {
                    if !pages.is_empty() {
                        div {
                            class: "{stage_class}",
                            tabindex: "0",
                            onkeydown: move |e| match e.key() {
                                Key::ArrowRight if has_next => {
                                    step_next(current_page, flip_dir, flip_seq, left_idx, right_idx, page_count, is_spread);
                                }
                                Key::ArrowLeft if has_prev => {
                                    step_prev(current_page, flip_dir, flip_seq, left_idx, is_spread);
                                }
                                Key::Escape if fullscreen() => fullscreen.set(false),
                                _ => {}
                            },

                            div { class: "flip-pill-wrap",
                                div { style: "display:flex;align-items:center;gap:8px;",
                                    UiIcon { icon: Icon::BookOpen, size: 17 }
                                    span { style: "font-weight:700;font-size:13px;", "Lembar Balik TBC" }
                                    span { style: "font-size:12px;color:#9ca3af;", "— {pages[left_idx].title}" }
                                }

                                div { class: "flip-pill-bar",
                                    button {
                                        class: "flip-pill-btn",
                                        r#type: "button",
                                        title: "Halaman sebelumnya",
                                        disabled: !has_prev,
                                        onclick: move |_| {
                                            step_prev(current_page, flip_dir, flip_seq, left_idx, is_spread);
                                        },
                                        UiIcon { icon: Icon::ArrowLeft, size: 16 }
                                    }
                                    span { class: "flip-pill-label", "{page_badge}" }
                                    button {
                                        class: "flip-pill-btn",
                                        r#type: "button",
                                        title: "Halaman berikutnya",
                                        disabled: !has_next,
                                        onclick: move |_| {
                                            step_next(current_page, flip_dir, flip_seq, left_idx, right_idx, page_count, is_spread);
                                        },
                                        UiIcon { icon: Icon::ArrowRight, size: 16 }
                                    }

                                    span { class: "flip-pill-sep" }

                                    button {
                                        class: "flip-pill-btn",
                                        r#type: "button",
                                        title: "Perkecil",
                                        disabled: zoom_pct() <= 100,
                                        onclick: move |_| zoom_pct.set(zoom_pct().saturating_sub(25).max(100)),
                                        "−"
                                    }
                                    span { class: "flip-pill-zoom", "{zoom_pct()}%" }
                                    button {
                                        class: "flip-pill-btn",
                                        r#type: "button",
                                        title: "Perbesar",
                                        disabled: zoom_pct() >= 200,
                                        onclick: move |_| zoom_pct.set((zoom_pct() + 25).min(200)),
                                        "+"
                                    }

                                    span { class: "flip-pill-sep" }

                                    button {
                                        class: if spread_mode() { "flip-pill-chip active" } else { "flip-pill-chip" },
                                        r#type: "button",
                                        title: "Ganti tampilan 1 atau 2 halaman",
                                        onclick: move |_| spread_mode.set(!spread_mode()),
                                        if spread_mode() { "2 Hal" } else { "1 Hal" }
                                    }

                                    button {
                                        class: "flip-pill-btn",
                                        r#type: "button",
                                        title: if fullscreen() { "Keluar layar penuh" } else { "Layar penuh" },
                                        onclick: move |_| fullscreen.set(!fullscreen()),
                                        if fullscreen() {
                                            UiIcon { icon: Icon::Close, size: 15 }
                                        } else {
                                            UiIcon { icon: Icon::ExternalLink, size: 15 }
                                        }
                                    }
                                }

                                if is_pemda {
                                    div { class: "toolbar",
                                        button {
                                            class: "btn btn-sm btn-danger",
                                            r#type: "button",
                                            disabled: deleting_id() == Some(pages[left_idx].id),
                                            onclick: {
                                                let id = pages[left_idx].id;
                                                let sp = pages[left_idx].storage_path.clone();
                                                let t = pages[left_idx].title.clone();
                                                let mut del = delete_item.clone();
                                                move |_| del(id, sp.clone(), t.clone())
                                            },
                                            if deleting_id() == Some(pages[left_idx].id) { "Menghapus…" } else { "Hapus Hal." }
                                        }
                                    }
                                }
                            }

                            div {
                                class: "flip-book-viewport",
                                onpointerdown: move |e| {
                                    swipe_start_x.set(Some(e.client_coordinates().x));
                                },
                                onpointerup: move |e| {
                                    if let Some(start_x) = swipe_start_x() {
                                        let dx = e.client_coordinates().x - start_x;
                                        swipe_start_x.set(None);
                                        if dx <= -45.0 && has_next {
                                            step_next(current_page, flip_dir, flip_seq, left_idx, right_idx, page_count, is_spread);
                                        } else if dx >= 45.0 && has_prev {
                                            step_prev(current_page, flip_dir, flip_seq, left_idx, is_spread);
                                        }
                                    }
                                },

                                div {
                                    key: "{flip_seq()}",
                                    class: "{frame_class}",
                                    style: "transform: scale({scale_factor:.2});",

                                    if let Some(r_idx) = right_idx {
                                        div {
                                            class: "flip-sheet flip-sheet-left",
                                            title: "Klik untuk halaman sebelumnya",
                                            onclick: move |_| {
                                                if has_prev {
                                                    step_prev(current_page, flip_dir, flip_seq, left_idx, is_spread);
                                                }
                                            },
                                            if let Some(url) = ctx.client.resolve_material_url(&pages[left_idx].url, pages[left_idx].storage_path.as_deref()) {
                                                img { src: "{url}", alt: "{pages[left_idx].title}", draggable: false }
                                            }
                                            span { class: "flip-page-num", "{left_idx + 1}" }
                                        }
                                        div {
                                            class: "flip-sheet flip-sheet-right",
                                            title: "Klik untuk halaman berikutnya",
                                            onclick: move |_| {
                                                if has_next {
                                                    step_next(current_page, flip_dir, flip_seq, left_idx, right_idx, page_count, is_spread);
                                                }
                                            },
                                            if let Some(url) = ctx.client.resolve_material_url(&pages[r_idx].url, pages[r_idx].storage_path.as_deref()) {
                                                img { src: "{url}", alt: "{pages[r_idx].title}", draggable: false }
                                            }
                                            span { class: "flip-page-num", "{r_idx + 1}" }
                                        }
                                    } else {
                                        div {
                                            class: "flip-sheet flip-sheet-single",
                                            onclick: move |_| {
                                                if has_next {
                                                    step_next(current_page, flip_dir, flip_seq, left_idx, right_idx, page_count, is_spread);
                                                } else if has_prev {
                                                    step_prev(current_page, flip_dir, flip_seq, left_idx, is_spread);
                                                }
                                            },
                                            if let Some(url) = ctx.client.resolve_material_url(&pages[left_idx].url, pages[left_idx].storage_path.as_deref()) {
                                                img {
                                                    src: "{url}",
                                                    alt: "{pages[left_idx].title}",
                                                    draggable: false,
                                                }
                                            }
                                            span { class: "flip-page-num", "{left_idx + 1} / {page_count}" }
                                        }
                                    }
                                }
                            }

                            div { class: "flip-thumbs",
                                for (idx, p) in pages.iter().enumerate() {
                                    if let Some(thumb_url) = ctx.client.resolve_material_url(&p.url, p.storage_path.as_deref()) {
                                        button {
                                            key: "{p.id}",
                                            class: if idx == left_idx || right_idx == Some(idx) { "flip-thumb-btn active" } else { "flip-thumb-btn" },
                                            r#type: "button",
                                            title: "{p.title}",
                                            onclick: move |_| {
                                                flip_dir.set(if idx >= left_idx { "next" } else { "prev" });
                                                flip_seq.set(flip_seq() + 1);
                                                current_page.set(idx);
                                            },
                                            img { src: "{thumb_url}", alt: "{p.title}", loading: "lazy" }
                                            span { class: "flip-thumb-num", "{idx + 1}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if downloads.is_empty() && pages.is_empty() {
                        div { class: "glass-card empty",
                            div { class: "empty-icon", UiIcon { icon: Icon::BookOpen, size: 24 } }
                            p { style: "margin:0;", "Belum ada materi. Administrator Pemda dapat mengunggahnya di atas." }
                        }
                    } else if !downloads.is_empty() {
                        div { class: "material-cards-2",
                            for item in downloads.iter() {
                                {
                                    let resolved = ctx.client.resolve_material_url(&item.url, item.storage_path.as_deref());
                                    rsx! {
                                        div { class: "glass-card",
                                            div { class: "material-card-row",
                                                div { class: "material-tile-icon", style: "background:#fef2f2;color:#ef4444;",
                                                    UiIcon { icon: Icon::FilePdf, size: 24 }
                                                }
                                                div { style: "flex:1;min-width:0;",
                                                    h4 { style: "margin:0 0 4px;font-size:15px;font-weight:700;color:#1f2937;", "{item.title}" }
                                                    p { style: "margin:0 0 12px;font-size:13px;color:#6b7280;",
                                                        if let Some(description) = item.description.clone().filter(|d| !d.trim().is_empty()) {
                                                            "{description}"
                                                        } else {
                                                            "Versi dokumen asli untuk dicetak atau dibaca."
                                                        }
                                                    }
                                                    div { class: "toolbar",
                                                        if !pages.is_empty() {
                                                            button {
                                                                class: "btn btn-sm btn-primary",
                                                                r#type: "button",
                                                                onclick: move |_| {
                                                                    current_page.set(0);
                                                                    fullscreen.set(true);
                                                                },
                                                                UiIcon { icon: Icon::BookOpen, size: 14 }
                                                                span { "Buka Lembar Balik ({page_count} Hal)" }
                                                            }
                                                        }
                                                        if let Some(url) = resolved {
                                                            button {
                                                                class: "btn btn-sm btn-danger",
                                                                r#type: "button",
                                                                onclick: {
                                                                    let u = url.clone();
                                                                    let mut open = try_open.clone();
                                                                    move |_| open(u.clone())
                                                                },
                                                                UiIcon { icon: Icon::Download, size: 14 }
                                                                span { "Buka / Unduh PDF" }
                                                            }
                                                            button {
                                                                class: "btn btn-sm btn-outline-blue",
                                                                r#type: "button",
                                                                onclick: {
                                                                    let u = url.clone();
                                                                    let cp = copy_url.clone();
                                                                    move |_| cp(u.clone())
                                                                },
                                                                UiIcon { icon: Icon::Copy, size: 14 }
                                                                span { "Salin Tautan" }
                                                            }
                                                        } else {
                                                            span { class: "badge badge-warn", "Tautan tidak tersedia" }
                                                        }
                                                        if is_pemda {
                                                            button {
                                                                class: "btn btn-sm",
                                                                r#type: "button",
                                                                disabled: deleting_id() == Some(item.id),
                                                                onclick: {
                                                                    let id = item.id;
                                                                    let sp = item.storage_path.clone();
                                                                    let t = item.title.clone();
                                                                    let mut del = delete_item.clone();
                                                                    move |_| del(id, sp.clone(), t.clone())
                                                                },
                                                                if deleting_id() == Some(item.id) { "Menghapus…" } else { "Hapus" }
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

fn step_prev(
    mut current_page: Signal<usize>,
    mut flip_dir: Signal<&'static str>,
    mut flip_seq: Signal<u64>,
    left_idx: usize,
    is_spread: bool,
) {
    if left_idx == 0 {
        return;
    }
    current_page.set(prev_page_idx(left_idx, is_spread));
    flip_dir.set("prev");
    flip_seq.set(flip_seq() + 1);
}

fn step_next(
    mut current_page: Signal<usize>,
    mut flip_dir: Signal<&'static str>,
    mut flip_seq: Signal<u64>,
    left_idx: usize,
    right_idx: Option<usize>,
    count: usize,
    is_spread: bool,
) {
    if count == 0 || right_idx.unwrap_or(left_idx) + 1 >= count {
        return;
    }
    current_page.set(next_page_idx(left_idx, right_idx, count, is_spread));
    flip_dir.set("next");
    flip_seq.set(flip_seq() + 1);
}

fn spread_pair(idx: usize, count: usize, spread: bool) -> (usize, Option<usize>) {
    if count == 0 {
        return (0, None);
    }
    let clamped = idx.min(count - 1);
    if !spread || clamped == 0 {
        return (clamped, None);
    }
    // Inner spread pairs: (1,2), (3,4), ... leaving cover (0) solo like HTMLFlipBook showCover=true.
    let left = if clamped % 2 == 1 { clamped } else { clamped - 1 };
    let right = if left + 1 < count { Some(left + 1) } else { None };
    (left, right)
}

fn prev_page_idx(left_idx: usize, spread: bool) -> usize {
    if !spread {
        return left_idx.saturating_sub(1);
    }
    if left_idx <= 1 {
        0
    } else {
        left_idx - 2
    }
}

fn next_page_idx(left_idx: usize, right_idx: Option<usize>, count: usize, spread: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if !spread {
        return (left_idx + 1).min(count - 1);
    }
    if left_idx == 0 {
        1.min(count - 1)
    } else {
        let cur_end = right_idx.unwrap_or(left_idx);
        (cur_end + 1).min(count - 1)
    }
}
