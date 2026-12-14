//! Self-contained SweetAlert2-style modals for CRUD notifications and delete confirmations.

use dioxus::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwalKind {
    Success,
    Error,
    Warning,
    Info,
}

pub fn classify_notice(message: &str) -> (SwalKind, &'static str) {
    let lower = message.trim().to_lowercase();

    if lower.contains("gagal")
        || lower.contains("tidak dapat")
        || lower.contains("error")
        || lower.contains("wajib")
        || lower.contains("tidak ditemukan")
        || lower.contains("tidak valid")
        || lower.contains("terputus")
        || lower.contains("pilih ")
    {
        return (SwalKind::Error, "Terjadi Kesalahan");
    }

    if lower.contains("dihapus")
        || lower.contains("dilepas")
        || lower.contains("dibatalkan")
        || lower.contains("hapus")
    {
        return (SwalKind::Success, "Berhasil Dihapus!");
    }

    if lower.contains("ditambahkan")
        || lower.contains("disimpan")
        || lower.contains("tersimpan")
        || lower.contains("dikirim")
        || lower.contains("dipublikasikan")
        || lower.contains("diterbitkan")
        || lower.contains("diunggah")
        || lower.contains("disalin")
        || lower.contains("tercatat")
    {
        return (SwalKind::Success, "Berhasil!");
    }

    if lower.contains("diperbarui")
        || lower.contains("diubah")
        || lower.contains("diaktifkan")
        || lower.contains("dinonaktifkan")
        || lower.contains("disetujui")
        || lower.contains("dihubungkan")
        || lower.contains("dikembalikan")
    {
        return (SwalKind::Success, "Berhasil Diperbarui!");
    }

    (SwalKind::Info, "Informasi")
}

#[component]
fn SwalIconBadge(kind: SwalKind) -> Element {
    let ring_class = match kind {
        SwalKind::Success => "swal-icon-ring is-success",
        SwalKind::Error => "swal-icon-ring is-error",
        SwalKind::Warning => "swal-icon-ring is-warning",
        SwalKind::Info => "swal-icon-ring is-info",
    };

    rsx! {
        div { class: "{ring_class}", "aria-hidden": "true",
            match kind {
                SwalKind::Success => rsx! {
                    svg {
                        view_box: "0 0 24 24",
                        width: "34",
                        height: "34",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2.6",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M5 13l4 4L19 7" }
                    }
                },
                SwalKind::Error => rsx! {
                    svg {
                        view_box: "0 0 24 24",
                        width: "32",
                        height: "32",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2.6",
                        stroke_linecap: "round",
                        path { d: "M7 7l10 10M17 7L7 17" }
                    }
                },
                SwalKind::Warning => rsx! {
                    svg {
                        view_box: "0 0 24 24",
                        width: "34",
                        height: "34",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2.6",
                        stroke_linecap: "round",
                        path { d: "M12 7v6M12 17h.01" }
                    }
                },
                SwalKind::Info => rsx! {
                    svg {
                        view_box: "0 0 24 24",
                        width: "34",
                        height: "34",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2.6",
                        stroke_linecap: "round",
                        path { d: "M12 11v6M12 7h.01" }
                    }
                },
            }
        }
    }
}

#[component]
pub fn SwalAlertModal(message: String, on_close: EventHandler<()>) -> Element {
    let (kind, title) = classify_notice(&message);
    let btn_class = if kind == SwalKind::Error {
        "btn btn-danger swal-primary-btn"
    } else {
        "glass-button-cta swal-primary-btn"
    };

    rsx! {
        div {
            class: "swal-backdrop",
            role: "dialog",
            "aria-modal": "true",
            "aria-labelledby": "swal-alert-title",
            onclick: move |_| on_close.call(()),
            div {
                class: "glass-card swal-card",
                onclick: move |evt| evt.stop_propagation(),
                SwalIconBadge { kind }
                h3 { id: "swal-alert-title", class: "swal-title", "{title}" }
                p { class: "swal-text", "{message}" }
                div { class: "swal-actions",
                    button {
                        class: "{btn_class}",
                        r#type: "button",
                        onclick: move |_| on_close.call(()),
                        "OK"
                    }
                }
            }
        }
    }
}

#[component]
pub fn SwalConfirmModal(
    title: String,
    message: String,
    confirm_label: String,
    #[props(default = "Batal".to_string())] cancel_label: String,
    #[props(default = false)] busy: bool,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: "swal-backdrop",
            role: "dialog",
            "aria-modal": "true",
            "aria-labelledby": "swal-confirm-title",
            onclick: move |_| {
                if !busy {
                    on_cancel.call(());
                }
            },
            div {
                class: "glass-card swal-card",
                onclick: move |evt| evt.stop_propagation(),
                SwalIconBadge { kind: SwalKind::Warning }
                h3 { id: "swal-confirm-title", class: "swal-title", "{title}" }
                p { class: "swal-text", "{message}" }
                div { class: "swal-actions",
                    button {
                        class: "btn",
                        r#type: "button",
                        disabled: busy,
                        onclick: move |_| on_cancel.call(()),
                        "{cancel_label}"
                    }
                    button {
                        class: "btn btn-danger",
                        r#type: "button",
                        disabled: busy,
                        onclick: move |_| on_confirm.call(()),
                        if busy { "Memproses…" } else { "{confirm_label}" }
                    }
                }
            }
        }
    }
}
