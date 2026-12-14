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
    let mut zoomed = use_signal(|| false);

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
                        "Gunakan tombol navigasi halaman untuk membalik lembar balik, atau unduh berkas PDF lengkap."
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

                rsx! {
                    if !pages.is_empty() {
                        div { class: "flip-stage",
                            div { class: "flip-toolbar",
                                div { style: "display:flex;align-items:center;gap:10px;",
                                    UiIcon { icon: Icon::BookOpen, size: 18 }
                                    span { style: "font-weight:700;font-size:14px;",
                                        "Lembar Balik · Halaman {active_idx + 1} / {page_count}"
                                    }
                                    span { style: "font-size:12px;color:#9ca3af;", "— {pages[active_idx].title}" }
                                }
                                div { class: "toolbar",
                                    button {
                                        class: "btn btn-sm",
                                        r#type: "button",
                                        disabled: active_idx == 0,
                                        onclick: move |_| current_page.set(active_idx.saturating_sub(1)),
                                        UiIcon { icon: Icon::ArrowLeft, size: 14 }
                                        span { "Sebelumnya" }
                                    }
                                    button {
                                        class: "btn btn-sm",
                                        r#type: "button",
                                        disabled: active_idx + 1 >= page_count,
                                        onclick: move |_| current_page.set((active_idx + 1).min(page_count - 1)),
                                        span { "Berikutnya" }
                                        UiIcon { icon: Icon::ArrowRight, size: 14 }
                                    }
                                    button {
                                        class: "btn btn-sm",
                                        r#type: "button",
                                        onclick: move |_| zoomed.set(!zoomed()),
                                        if zoomed() { "Normal" } else { "Perbesar" }
                                    }
                                    if let Some(resolved) = ctx.client.resolve_material_url(&pages[active_idx].url, pages[active_idx].storage_path.as_deref()) {
                                        button {
                                            class: "btn btn-sm btn-primary",
                                            r#type: "button",
                                            onclick: {
                                                let mut open = try_open.clone();
                                                move |_| open(resolved.clone())
                                            },
                                            UiIcon { icon: Icon::ExternalLink, size: 14 }
                                            span { "Buka" }
                                        }
                                    }
                                    if is_pemda {
                                        button {
                                            class: "btn btn-sm btn-danger",
                                            r#type: "button",
                                            disabled: deleting_id() == Some(pages[active_idx].id),
                                            onclick: {
                                                let id = pages[active_idx].id;
                                                let sp = pages[active_idx].storage_path.clone();
                                                let t = pages[active_idx].title.clone();
                                                let mut del = delete_item.clone();
                                                move |_| del(id, sp.clone(), t.clone())
                                            },
                                            if deleting_id() == Some(pages[active_idx].id) { "Menghapus…" } else { "Hapus" }
                                        }
                                    }
                                }
                            }

                            div { class: "flip-viewport",
                                if let Some(resolved) = ctx.client.resolve_material_url(&pages[active_idx].url, pages[active_idx].storage_path.as_deref()) {
                                    img {
                                        class: if zoomed() { "flip-image zoomed" } else { "flip-image" },
                                        src: "{resolved}",
                                        alt: "{pages[active_idx].title}",
                                    }
                                } else {
                                    div { style: "color:#9ca3af;text-align:center;",
                                        "Tautan gambar halaman ini tidak valid atau belum tersedia."
                                    }
                                }
                            }

                            div { class: "flip-thumbs",
                                for (idx, p) in pages.iter().enumerate() {
                                    if let Some(thumb_url) = ctx.client.resolve_material_url(&p.url, p.storage_path.as_deref()) {
                                        button {
                                            class: if idx == active_idx { "flip-thumb-btn active" } else { "flip-thumb-btn" },
                                            r#type: "button",
                                            title: "{p.title}",
                                            onclick: move |_| current_page.set(idx),
                                            img { src: "{thumb_url}", alt: "{p.title}", loading: "lazy" }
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
