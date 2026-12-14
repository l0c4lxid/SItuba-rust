use dioxus::prelude::*;
use serde_json::json;
use situba_core::{NewsInput, NewsPost, Profile, Role, BUCKET_NEWS_IMAGES};
use std::collections::HashMap;
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{
    fmt_datetime_id, guess_mime, pick_file, sanitize_filename, ErrorBox, Loading, PickedFile,
};
use crate::ui::icons::{Icon, UiIcon};
use crate::ui::shell::Screen;

const MAX_NEWS_IMAGE_BYTES: usize = 5 * 1024 * 1024;

fn can_publish_post(role: Role, my_id: Uuid, post: &NewsPost) -> bool {
    role == Role::Pemda || (role == Role::Puskesmas && post.user_id == my_id)
}

fn can_modify_post(role: Role, my_id: Uuid, post: &NewsPost) -> bool {
    role == Role::Pemda || (post.user_id == my_id && post.status == "pending")
}

fn excerpt(text: &str, max_chars: usize) -> String {
    let trimmed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    let mut count = 0usize;
    for ch in trimmed.chars() {
        if count >= max_chars {
            out.push('…');
            return out;
        }
        out.push(ch);
        count += 1;
    }
    out
}

#[component]
pub fn NewsList(nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let role = ctx.profile.as_ref().map(|p| p.role).unwrap_or(Role::Kader);
    let my_id = ctx.profile.as_ref().map(|p| p.id).unwrap_or_default();

    let mut search = use_signal(String::new);
    let mut status_filter = use_signal(|| "all".to_string());
    let mut busy_id = use_signal(|| None::<Uuid>);
    let mut confirm_delete = use_signal(|| None::<Uuid>);
    let mut error_msg = use_signal(|| None::<String>);

    let ctx_res = ctx.clone();
    let data = use_resource(move || {
        let client = ctx_res.client.clone();
        let token = token.clone();
        async move {
            let posts = client.news_posts(&token).await?;
            let profiles = client.managed_profiles(&token).await.unwrap_or_default();
            Ok::<_, situba_core::Error>((posts, profiles))
        }
    });

    let content = data.read();
    let (posts, profiles) = match &*content {
        None => return rsx! { Loading {} },
        Some(Err(e)) => return rsx! { ErrorBox { message: e.user_message() } },
        Some(Ok(tuple)) => tuple,
    };

    let author_map: HashMap<Uuid, &Profile> = profiles.iter().map(|p| (p.id, p)).collect();

    let total_count = posts.len();
    let pending_count = posts.iter().filter(|p| p.status == "pending").count();
    let published_count = posts.iter().filter(|p| p.status == "published").count();

    let q = search().trim().to_lowercase();
    let f_status = status_filter();
    let filtered: Vec<&NewsPost> = posts
        .iter()
        .filter(|post| {
            if f_status != "all" && post.status != f_status {
                return false;
            }
            if !q.is_empty() {
                let author_name = author_map
                    .get(&post.user_id)
                    .map(|p| p.name.to_lowercase())
                    .unwrap_or_default();
                if !post.title.to_lowercase().contains(&q)
                    && !post.content.to_lowercase().contains(&q)
                    && !author_name.contains(&q)
                {
                    return false;
                }
            }
            true
        })
        .collect();

    let mut data_handle = data;

    rsx! {
        // 3 summary KPI cards
        section { class: "kpi-grid", style: "grid-template-columns: repeat(3, minmax(0, 1fr));",
            div { class: "glass-card stat-card",
                div { class: "stat-top",
                    div {
                        p { class: "stat-label", "Total Berita" }
                        h3 { class: "stat-value", "{total_count}" }
                    }
                    div { class: "stat-icon-box",
                        UiIcon { icon: Icon::Newspaper, size: 22 }
                    }
                }
                div { class: "stat-foot",
                    span { class: "stat-trend-ok", "Semua kiriman" }
                    span { "berita & testimoni" }
                }
            }

            div { class: "glass-card stat-card",
                div { class: "stat-top",
                    div {
                        p { class: "stat-label", "Menunggu Publikasi" }
                        h3 { class: "stat-value", "{pending_count}" }
                    }
                    div { class: "stat-icon-box", style: "background:linear-gradient(135deg,#F59E0B,#D97706);box-shadow:0 10px 18px rgba(245,158,11,0.25);",
                        UiIcon { icon: Icon::Clock, size: 22 }
                    }
                }
                div { class: "stat-foot",
                    span { class: "stat-trend-info", "Draft / Pending" }
                    span { "menunggu tinjauan" }
                }
            }

            div { class: "glass-card stat-card",
                div { class: "stat-top",
                    div {
                        p { class: "stat-label", "Sudah Tayang" }
                        h3 { class: "stat-value", "{published_count}" }
                    }
                    div { class: "stat-icon-box", style: "background:linear-gradient(135deg,#3B82F6,#2563EB);box-shadow:0 10px 18px rgba(59,130,246,0.25);",
                        UiIcon { icon: Icon::Megaphone, size: 22 }
                    }
                }
                div { class: "stat-foot",
                    span { class: "stat-trend-ok", "Dipublikasikan" }
                    span { "dapat dibaca semua peran" }
                }
            }
        }

        if let Some(msg) = error_msg() {
            ErrorBox { message: msg }
        }

        div { class: "glass-card",
            div { class: "card-head",
                div {
                    h3 { class: "card-title", "Berita & Testimoni SITUBA" }
                    p { class: "card-sub",
                        if role == Role::Pemda {
                            "Kelola seluruh berita & testimoni dari Puskesmas, Kelurahan, dan Kader."
                        } else if role == Role::Puskesmas {
                            "Baca berita resmi dan tulis atau publikasikan berita wilayah Anda."
                        } else {
                            "Baca berita resmi SITUBA dan kirimkan cerita atau testimoni lapangan."
                        }
                    }
                }
                button {
                    class: "btn btn-primary",
                    onclick: move |_| nav.set(Screen::NewsCreate),
                    UiIcon { icon: Icon::AddCircle, size: 16 }
                    span { "Tulis Berita" }
                }
            }

            div { class: "toolbar",
                div { class: "search-box",
                    UiIcon { icon: Icon::Search, size: 16 }
                    input {
                        placeholder: "Cari judul, isi berita, atau nama penulis…",
                        value: "{search}",
                        oninput: move |e| search.set(e.value()),
                    }
                }
                select {
                    class: "select",
                    value: "{status_filter}",
                    onchange: move |e| status_filter.set(e.value()),
                    option { value: "all", "Semua Status ({total_count})" }
                    option { value: "published", "Dipublikasikan ({published_count})" }
                    option { value: "pending", "Menunggu Publikasi ({pending_count})" }
                }
            }

            if filtered.is_empty() {
                div { class: "empty",
                    div { class: "empty-icon",
                        UiIcon { icon: Icon::Newspaper, size: 24 }
                    }
                    h4 { "Belum ada berita" }
                    p { "Belum ada berita atau testimoni yang cocok dengan filter saat ini." }
                }
            } else {
                div { style: "display:flex;flex-direction:column;gap:14px;",
                    for post in filtered {
                        {
                            let post_id = post.id;
                            let is_pending = post.status == "pending";
                            let can_pub = can_publish_post(role, my_id, post);
                            let can_mod = can_modify_post(role, my_id, post);
                            let is_busy = busy_id() == Some(post_id);
                            let is_confirming_del = confirm_delete() == Some(post_id);

                            let thumb_url = post
                                .image_path
                                .as_deref()
                                .filter(|s| !s.is_empty())
                                .map(|p| ctx.client.public_object_url(BUCKET_NEWS_IMAGES, p));

                            let (author_label, author_role) = author_map
                                .get(&post.user_id)
                                .map(|p| (p.name.clone(), p.role.label().to_string()))
                                .unwrap_or_else(|| ("Kontributor SITUBA".to_string(), String::new()));

                            let ts_label = fmt_datetime_id(post.published_at.or(post.created_at));
                            let snippet = excerpt(&post.content, 170);
                            let img_path_for_del = post.image_path.clone();

                            let ctx_pub = ctx.clone();
                            let ctx_del = ctx.clone();

                            rsx! {
                                div { key: "{post_id}", class: "news-card",
                                    div { style: "display:flex;gap:16px;align-items:flex-start;flex:1;min-width:0;",
                                        if let Some(url) = thumb_url {
                                            img { class: "news-thumb", src: "{url}", alt: "{post.title}" }
                                        }
                                        div { style: "flex:1;min-width:0;",
                                            div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin-bottom:6px;",
                                                if is_pending {
                                                    span { class: "badge badge-warn",
                                                        UiIcon { icon: Icon::Clock, size: 12 }
                                                        "Menunggu Publikasi"
                                                    }
                                                } else {
                                                    span { class: "badge badge-ok",
                                                        UiIcon { icon: Icon::CheckDouble, size: 12 }
                                                        "Dipublikasikan"
                                                    }
                                                }
                                                span { style: "font-size:12px;color:var(--muted);",
                                                    "{author_label}"
                                                    if !author_role.is_empty() {
                                                        " ({author_role})"
                                                    }
                                                    " • {ts_label}"
                                                }
                                            }
                                            h4 {
                                                style: "margin:0 0 6px;font-size:16px;font-weight:700;color:var(--glass-heading);cursor:pointer;",
                                                onclick: move |_| nav.set(Screen::NewsDetail(post_id)),
                                                "{post.title}"
                                            }
                                            p { style: "margin:0;font-size:13px;color:#4b5563;line-height:1.5;",
                                                "{snippet}"
                                            }
                                        }
                                    }

                                    div { class: "btn-group", style: "flex-shrink:0;",
                                        button {
                                            class: "btn btn-secondary btn-sm",
                                            onclick: move |_| nav.set(Screen::NewsDetail(post_id)),
                                            UiIcon { icon: Icon::Eye, size: 14 }
                                            span { "Baca" }
                                        }
                                        if can_pub {
                                            if is_pending {
                                                button {
                                                    class: "btn btn-primary btn-sm",
                                                    disabled: is_busy,
                                                    onclick: move |_| {
                                                        let client = ctx_pub.client.clone();
                                                        let token = ctx_pub.token().unwrap_or_default();
                                                        let ctx_done = ctx_pub.clone();
                                                        busy_id.set(Some(post_id));
                                                        error_msg.set(None);
                                                        spawn(async move {
                                                            match client.publish_news(&token, post_id, my_id).await {
                                                                Ok(_) => {
                                                                    ctx_done.notify("Berita berhasil dipublikasikan.");
                                                                    data_handle.restart();
                                                                }
                                                                Err(e) => error_msg.set(Some(e.user_message())),
                                                            }
                                                            busy_id.set(None);
                                                        });
                                                    },
                                                    UiIcon { icon: Icon::Megaphone, size: 14 }
                                                    span { "Publikasikan" }
                                                }
                                            } else {
                                                button {
                                                    class: "btn btn-secondary btn-sm",
                                                    disabled: is_busy,
                                                    onclick: move |_| {
                                                        let client = ctx_pub.client.clone();
                                                        let token = ctx_pub.token().unwrap_or_default();
                                                        let ctx_done = ctx_pub.clone();
                                                        busy_id.set(Some(post_id));
                                                        error_msg.set(None);
                                                        spawn(async move {
                                                            match client.unpublish_news(&token, post_id).await {
                                                                Ok(_) => {
                                                                    ctx_done.notify("Berita dikembalikan ke draft.");
                                                                    data_handle.restart();
                                                                }
                                                                Err(e) => error_msg.set(Some(e.user_message())),
                                                            }
                                                            busy_id.set(None);
                                                        });
                                                    },
                                                    UiIcon { icon: Icon::Undo, size: 14 }
                                                    span { "Tarik Draft" }
                                                }
                                            }
                                        }
                                        if can_mod {
                                            button {
                                                class: "btn btn-secondary btn-sm",
                                                onclick: move |_| nav.set(Screen::NewsEdit(post_id)),
                                                UiIcon { icon: Icon::Edit, size: 14 }
                                                span { "Edit" }
                                            }
                                            if is_confirming_del {
                                                button {
                                                    class: "btn btn-danger btn-sm",
                                                    disabled: is_busy,
                                                    onclick: move |_| {
                                                        let client = ctx_del.client.clone();
                                                        let token = ctx_del.token().unwrap_or_default();
                                                        let ctx_done = ctx_del.clone();
                                                        let img_opt = img_path_for_del.clone();
                                                        busy_id.set(Some(post_id));
                                                        error_msg.set(None);
                                                        spawn(async move {
                                                            match client.delete_news(&token, post_id).await {
                                                                Ok(_) => {
                                                                    if let Some(path) = img_opt {
                                                                        let _ = client
                                                                            .delete_object(&token, BUCKET_NEWS_IMAGES, &path)
                                                                            .await;
                                                                    }
                                                                    ctx_done.notify("Berita dihapus.");
                                                                    confirm_delete.set(None);
                                                                    data_handle.restart();
                                                                }
                                                                Err(e) => error_msg.set(Some(e.user_message())),
                                                            }
                                                            busy_id.set(None);
                                                        });
                                                    },
                                                    "Ya, Hapus"
                                                }
                                                button {
                                                    class: "btn btn-ghost btn-sm",
                                                    onclick: move |_| confirm_delete.set(None),
                                                    "Batal"
                                                }
                                            } else {
                                                button {
                                                    class: "btn btn-danger btn-sm",
                                                    onclick: move |_| confirm_delete.set(Some(post_id)),
                                                    UiIcon { icon: Icon::Trash, size: 14 }
                                                    span { "Hapus" }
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

#[component]
pub fn NewsForm(nav: Signal<Screen>, existing_id: Option<Uuid>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();

    let Some(edit_id) = existing_id else {
        return rsx! { NewsFormInner { existing: None, nav } };
    };

    let post_res = use_resource(move || {
        let client = ctx.client.clone();
        let token = token.clone();
        async move { client.news_post(&token, edit_id).await }
    });

    let out = match &*post_res.read() {
        None => rsx! { Loading {} },
        Some(Err(e)) => rsx! { ErrorBox { message: e.user_message() } },
        Some(Ok(None)) => rsx! {
            div { class: "glass-card empty",
                h4 { "Berita tidak ditemukan" }
                p { "Data berita yang Anda cari tidak tersedia atau telah dihapus." }
                button {
                    class: "btn btn-secondary",
                    onclick: move |_| nav.set(Screen::News),
                    "Kembali ke Daftar Berita"
                }
            }
        },
        Some(Ok(Some(post))) => rsx! { NewsFormInner { existing: Some(post.clone()), nav } },
    };
    out
}

#[component]
fn NewsFormInner(existing: Option<NewsPost>, nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let role = ctx.profile.as_ref().map(|p| p.role).unwrap_or(Role::Kader);
    let my_id = ctx.profile.as_ref().map(|p| p.id).unwrap_or_default();
    let is_edit = existing.is_some();

    let mut title = use_signal(|| {
        existing
            .as_ref()
            .map(|p| p.title.clone())
            .unwrap_or_default()
    });
    let mut content = use_signal(|| {
        existing
            .as_ref()
            .map(|p| p.content.clone())
            .unwrap_or_default()
    });
    let mut existing_image_path =
        use_signal(|| existing.as_ref().and_then(|p| p.image_path.clone()));
    let mut pending_image = use_signal(|| None::<PickedFile>);
    let mut remove_existing_image = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut saving = use_signal(|| false);

    let edit_post_id = existing.as_ref().map(|p| p.id);
    let original_image_path = existing.as_ref().and_then(|p| p.image_path.clone());

    let pick_image = move |_| {
        error.set(None);
        spawn(async move {
            match pick_file(
                "Pilih Gambar Sampul",
                "Gambar",
                &["png", "jpg", "jpeg", "webp"],
            )
            .await
            {
                Ok(Some(file)) => {
                    if file.bytes.len() > MAX_NEWS_IMAGE_BYTES {
                        error.set(Some("Ukuran gambar maksimal 5 MB.".into()));
                        return;
                    }
                    error.set(None);
                    remove_existing_image.set(false);
                    pending_image.set(Some(file));
                }
                Ok(None) => {}
                Err(e) => error.set(Some(e)),
            }
        });
    };

    let clear_image = move |_| {
        pending_image.set(None);
        if existing_image_path().is_some() {
            remove_existing_image.set(true);
            existing_image_path.set(None);
        }
    };

    let ctx_save = ctx.clone();
    let submit = move |evt: FormEvent| {
        evt.prevent_default();
        if saving() {
            return;
        }
        let clean_title = title().trim().to_string();
        let clean_content = content().trim().to_string();
        if clean_title.len() < 3 {
            error.set(Some("Judul berita minimal 3 karakter.".into()));
            return;
        }
        if clean_content.len() < 10 {
            error.set(Some("Isi berita atau testimoni minimal 10 karakter.".into()));
            return;
        }

        saving.set(true);
        error.set(None);

        let client = ctx_save.client.clone();
        let token = ctx_save.token().unwrap_or_default();
        let ctx_done = ctx_save.clone();
        let staged = pending_image();
        let orig_img = original_image_path.clone();
        let drop_old = remove_existing_image();
        let kept_img = existing_image_path();

        spawn(async move {
            let mut next_image_path = if drop_old { None } else { kept_img };

            if let Some(file) = staged {
                let safe = sanitize_filename(&file.name);
                let object_path = format!("{my_id}/{}-{safe}", Uuid::new_v4());
                let mime = guess_mime(&file.name);
                match client
                    .upload_object(&token, BUCKET_NEWS_IMAGES, &object_path, file.bytes, mime, true)
                    .await
                {
                    Ok(_) => next_image_path = Some(object_path),
                    Err(e) => {
                        error.set(Some(e.user_message()));
                        saving.set(false);
                        return;
                    }
                }
            }

            let res = if let Some(post_id) = edit_post_id {
                client
                    .update_news(
                        &token,
                        post_id,
                        &json!({
                            "title": clean_title,
                            "content": clean_content,
                            "image_path": next_image_path,
                        }),
                    )
                    .await
            } else {
                let input = NewsInput {
                    title: clean_title,
                    content: clean_content,
                    image_path: next_image_path.clone(),
                };
                client.create_news(&token, my_id, &input).await
            };

            match res {
                Ok(saved) => {
                    if let Some(old_path) = orig_img {
                        if saved.image_path.as_deref() != Some(old_path.as_str()) {
                            let _ = client
                                .delete_object(&token, BUCKET_NEWS_IMAGES, &old_path)
                                .await;
                        }
                    }
                    ctx_done.notify(if edit_post_id.is_some() {
                        "Berita berhasil diperbarui."
                    } else {
                        "Berita berhasil disimpan sebagai draft."
                    });
                    nav.set(Screen::NewsDetail(saved.id));
                }
                Err(e) => {
                    error.set(Some(e.user_message()));
                    saving.set(false);
                }
            }
        });
    };

    let current_img_url = existing_image_path()
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|p| ctx.client.public_object_url(BUCKET_NEWS_IMAGES, p));

    rsx! {
        div { class: "page-actions-bar",
            button {
                class: "btn btn-secondary",
                onclick: move |_| nav.set(Screen::News),
                UiIcon { icon: Icon::ArrowLeft, size: 16 }
                span { "Kembali ke Daftar Berita" }
            }
        }

        form { class: "glass-card", onsubmit: submit,
            div { class: "card-head",
                div {
                    h3 { class: "card-title",
                        if is_edit { "Edit Berita / Testimoni" } else { "Tulis Berita / Testimoni Baru" }
                    }
                    p { class: "card-sub",
                        "Bagikan kegiatan skrining, edukasi TB, atau testimoni kader dan masyarakat."
                    }
                }
                button {
                    r#type: "submit",
                    class: "btn btn-primary",
                    disabled: saving(),
                    UiIcon { icon: Icon::Check, size: 16 }
                    span {
                        if saving() { "Menyimpan…" } else if is_edit { "Simpan Perubahan" } else { "Simpan Berita" }
                    }
                }
            }

            if role != Role::Pemda && role != Role::Puskesmas {
                div { class: "alert alert-info",
                    UiIcon { icon: Icon::Info, size: 16 }
                    span { "Kiriman Anda akan berstatus Menunggu Publikasi dan ditinjau oleh admin Pemda sebelum tayang untuk semua pengguna." }
                }
            } else {
                div { class: "alert alert-info",
                    UiIcon { icon: Icon::Info, size: 16 }
                    span { "Berita baru disimpan sebagai draft/pending terlebih dahulu, lalu dapat langsung dipublikasikan dari halaman detail atau daftar berita." }
                }
            }

            if let Some(msg) = error() {
                ErrorBox { message: msg }
            }

            div { class: "form-grid",
                div { class: "field span-12",
                    label { r#for: "news-title", "Judul Berita / Testimoni" }
                    input {
                        id: "news-title",
                        required: true,
                        placeholder: "Contoh: Skrining Aktif TB di RW 04 Berjalan Lancar",
                        value: "{title}",
                        oninput: move |e| title.set(e.value()),
                    }
                }

                div { class: "field span-12",
                    label { r#for: "news-content", "Isi Berita / Testimoni" }
                    textarea {
                        id: "news-content",
                        required: true,
                        style: "min-height:200px;line-height:1.6;",
                        placeholder: "Tuliskan laporan kegiatan, kisah lapangan, atau informasi edukasi kesehatan…",
                        value: "{content}",
                        oninput: move |e| content.set(e.value()),
                    }
                }

                div { class: "field span-12",
                    label { "Gambar Sampul (Opsional, PNG/JPG/WEBP maks 5 MB)" }
                    div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:12px;",
                        button {
                            r#type: "button",
                            class: "btn btn-secondary",
                            onclick: pick_image,
                            UiIcon { icon: Icon::Upload, size: 16 }
                            span { "Pilih Gambar Sampul" }
                        }
                        if let Some(file) = pending_image() {
                            span { class: "badge badge-info",
                                "{file.name} ({file.bytes.len() / 1024} KB siap diunggah)"
                            }
                            button {
                                r#type: "button",
                                class: "btn btn-ghost btn-sm",
                                onclick: clear_image,
                                "Hapus Pilihan"
                            }
                        } else if current_img_url.is_some() {
                            span { class: "badge badge-ok", "Gambar sampul tersimpan" }
                            button {
                                r#type: "button",
                                class: "btn btn-ghost btn-sm",
                                onclick: clear_image,
                                "Hapus Gambar"
                            }
                        }
                    }

                    if pending_image().is_none() {
                        if let Some(url) = current_img_url {
                            div { style: "margin-top:12px;",
                                img { class: "news-thumb", style: "width:220px;height:140px;", src: "{url}", alt: "Sampul saat ini" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn NewsDetail(id: Uuid, nav: Signal<Screen>) -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let role = ctx.profile.as_ref().map(|p| p.role).unwrap_or(Role::Kader);
    let my_id = ctx.profile.as_ref().map(|p| p.id).unwrap_or_default();

    let mut busy = use_signal(|| false);
    let mut confirm_delete = use_signal(|| false);
    let mut error_msg = use_signal(|| None::<String>);

    let ctx_res = ctx.clone();
    let data = use_resource(move || {
        let client = ctx_res.client.clone();
        let token = token.clone();
        async move {
            let post = client.news_post(&token, id).await?;
            let profiles = client.managed_profiles(&token).await.unwrap_or_default();
            Ok::<_, situba_core::Error>((post, profiles))
        }
    });

    let mut data_handle = data;
    let content = data.read();
    let (post_opt, profiles) = match &*content {
        None => return rsx! { Loading {} },
        Some(Err(e)) => return rsx! { ErrorBox { message: e.user_message() } },
        Some(Ok(tuple)) => tuple,
    };

    let Some(post) = post_opt.clone() else {
        return rsx! {
            div { class: "glass-card empty",
                h4 { "Berita tidak ditemukan" }
                p { "Berita tidak tersedia atau Anda tidak memiliki akses untuk melihatnya." }
                button {
                    class: "btn btn-secondary",
                    onclick: move |_| nav.set(Screen::News),
                    "Kembali ke Daftar Berita"
                }
            }
        };
    };

    let author = profiles.iter().find(|p| p.id == post.user_id);
    let author_name = author
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Kontributor SITUBA".to_string());
    let author_role = author
        .map(|p| p.role.label().to_string())
        .unwrap_or_default();

    let is_pending = post.status == "pending";
    let can_pub = can_publish_post(role, my_id, &post);
    let can_mod = can_modify_post(role, my_id, &post);

    let img_url = post
        .image_path
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|p| ctx.client.public_object_url(BUCKET_NEWS_IMAGES, p));
    let img_path_for_del = post.image_path.clone();

    let ctx_pub = ctx.clone();
    let ctx_del = ctx.clone();

    rsx! {
        div { class: "page-actions-bar",
            button {
                class: "btn btn-secondary",
                onclick: move |_| nav.set(Screen::News),
                UiIcon { icon: Icon::ArrowLeft, size: 16 }
                span { "Kembali ke Daftar Berita" }
            }
            div { class: "btn-group",
                if can_pub {
                    if is_pending {
                        button {
                            class: "btn btn-primary",
                            disabled: busy(),
                            onclick: move |_| {
                                let client = ctx_pub.client.clone();
                                let token = ctx_pub.token().unwrap_or_default();
                                let ctx_done = ctx_pub.clone();
                                busy.set(true);
                                error_msg.set(None);
                                spawn(async move {
                                    match client.publish_news(&token, id, my_id).await {
                                        Ok(_) => {
                                            ctx_done.notify("Berita berhasil dipublikasikan.");
                                            data_handle.restart();
                                        }
                                        Err(e) => error_msg.set(Some(e.user_message())),
                                    }
                                    busy.set(false);
                                });
                            },
                            UiIcon { icon: Icon::Megaphone, size: 16 }
                            span { "Publikasikan" }
                        }
                    } else {
                        button {
                            class: "btn btn-secondary",
                            disabled: busy(),
                            onclick: move |_| {
                                let client = ctx_pub.client.clone();
                                let token = ctx_pub.token().unwrap_or_default();
                                let ctx_done = ctx_pub.clone();
                                busy.set(true);
                                error_msg.set(None);
                                spawn(async move {
                                    match client.unpublish_news(&token, id).await {
                                        Ok(_) => {
                                            ctx_done.notify("Berita dikembalikan ke draft.");
                                            data_handle.restart();
                                        }
                                        Err(e) => error_msg.set(Some(e.user_message())),
                                    }
                                    busy.set(false);
                                });
                            },
                            UiIcon { icon: Icon::Undo, size: 16 }
                            span { "Tarik Draft" }
                        }
                    }
                }
                if can_mod {
                    button {
                        class: "btn btn-secondary",
                        onclick: move |_| nav.set(Screen::NewsEdit(id)),
                        UiIcon { icon: Icon::Edit, size: 16 }
                        span { "Edit" }
                    }
                    if confirm_delete() {
                        button {
                            class: "btn btn-danger",
                            disabled: busy(),
                            onclick: move |_| {
                                let client = ctx_del.client.clone();
                                let token = ctx_del.token().unwrap_or_default();
                                let ctx_done = ctx_del.clone();
                                let img_opt = img_path_for_del.clone();
                                busy.set(true);
                                error_msg.set(None);
                                spawn(async move {
                                    match client.delete_news(&token, id).await {
                                        Ok(_) => {
                                            if let Some(path) = img_opt {
                                                let _ = client
                                                    .delete_object(&token, BUCKET_NEWS_IMAGES, &path)
                                                    .await;
                                            }
                                            ctx_done.notify("Berita dihapus.");
                                            nav.set(Screen::News);
                                        }
                                        Err(e) => {
                                            error_msg.set(Some(e.user_message()));
                                            busy.set(false);
                                        }
                                    }
                                });
                            },
                            "Ya, Hapus Berita"
                        }
                        button {
                            class: "btn btn-ghost",
                            onclick: move |_| confirm_delete.set(false),
                            "Batal"
                        }
                    } else {
                        button {
                            class: "btn btn-danger",
                            onclick: move |_| confirm_delete.set(true),
                            UiIcon { icon: Icon::Trash, size: 16 }
                            span { "Hapus" }
                        }
                    }
                }
            }
        }

        if let Some(msg) = error_msg() {
            ErrorBox { message: msg }
        }

        article { class: "glass-card",
            if let Some(url) = img_url {
                img { class: "news-hero-img", src: "{url}", alt: "{post.title}" }
            }

            div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:10px;margin-bottom:10px;",
                if is_pending {
                    span { class: "badge badge-warn",
                        UiIcon { icon: Icon::Clock, size: 13 }
                        "Menunggu Publikasi"
                    }
                } else {
                    span { class: "badge badge-ok",
                        UiIcon { icon: Icon::CheckDouble, size: 13 }
                        "Dipublikasikan"
                    }
                }
                span { style: "font-size:13px;color:var(--muted);",
                    "Ditulis oleh "
                    strong { "{author_name}" }
                    if !author_role.is_empty() {
                        " ({author_role})"
                    }
                }
                span { style: "font-size:13px;color:var(--muted);",
                    "• Dibuat {fmt_datetime_id(post.created_at)}"
                }
                if let Some(pub_at) = post.published_at {
                    span { style: "font-size:13px;color:var(--muted);",
                        "• Tayang {fmt_datetime_id(Some(pub_at))}"
                    }
                }
            }

            h2 { style: "margin:0 0 18px;font-size:24px;font-weight:800;color:var(--glass-heading);line-height:1.3;",
                "{post.title}"
            }

            div { style: "display:flex;flex-direction:column;gap:12px;font-size:15px;line-height:1.75;color:#1f2937;",
                for (idx, para) in post.content.split('\n').enumerate() {
                    if !para.trim().is_empty() {
                        p { key: "{idx}", style: "margin:0;", "{para}" }
                    }
                }
            }
        }
    }
}
