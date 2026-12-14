use dioxus::prelude::*;
use situba_core::auth::display_phone;
use situba_core::Profile;

use crate::state::AppContext;
use crate::ui::components::{text_or_dash, ErrorBox, Loading};
use crate::ui::icons::{Icon, UiIcon};

#[component]
pub fn MitraInfo() -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let profile = ctx.profile.cloned();
    let supervisor_id = profile.as_ref().and_then(|p| p.supervisor_id);
    let kelurahan_id = profile.as_ref().and_then(|p| p.kelurahan_user_id);

    let data = use_resource(move || {
        let client = ctx.client.clone();
        let token = token.clone();
        async move {
            let puskesmas = match supervisor_id {
                Some(id) => client
                    .profile(&token, id)
                    .await
                    .map_err(|e| e.user_message())?,
                None => None,
            };
            let kelurahan = match kelurahan_id {
                Some(id) => client
                    .profile(&token, id)
                    .await
                    .map_err(|e| e.user_message())?,
                None => None,
            };
            Ok::<(Option<Profile>, Option<Profile>), String>((puskesmas, kelurahan))
        }
    });

    match data.cloned() {
        None => rsx! { Loading {} },
        Some(Err(message)) => rsx! { ErrorBox { message } },
        Some(Ok((puskesmas, kelurahan))) => rsx! {
            div { class: "glass-card", style: "margin-bottom:20px;",
                h3 { class: "card-title", "Mitra" }
                p { class: "card-sub", "Informasi puskesmas induk dan kelurahan mitra kader." }
            }

            div { class: "grid-2",
                // Puskesmas Induk Card
                div { class: "glass-card",
                    div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                        div { class: "chart-icon-pill pill-emerald",
                            UiIcon { icon: Icon::Hospital, size: 20 }
                        }
                        div {
                            h4 { class: "card-title", style: "font-size:16px;", "Puskesmas Induk" }
                            p { class: "card-sub", "Info puskesmas yang menaungi kader." }
                        }
                    }

                    if let Some(p) = puskesmas {
                        div { class: "info-row",
                            span { style: "color:#10B981;margin-top:2px;", UiIcon { icon: Icon::Hospital, size: 17 } }
                            div {
                                p { class: "info-label", "Nama Puskesmas" }
                                p { class: "info-value", "{p.name}" }
                                p { class: "cell-sub", "{text_or_dash(p.organization.as_deref())}" }
                            }
                        }
                        div { class: "info-row",
                            span { style: "color:#10B981;margin-top:2px;", UiIcon { icon: Icon::MapPin, size: 17 } }
                            div {
                                p { class: "info-label", "Alamat" }
                                p { class: "info-value", style: "font-weight:500;", "{text_or_dash(p.address.as_deref())}" }
                            }
                        }
                        div { class: "info-row",
                            span { style: "color:#10B981;margin-top:2px;", UiIcon { icon: Icon::Phone, size: 17 } }
                            div {
                                p { class: "info-label", "Kontak" }
                                p { class: "info-value", style: "font-weight:500;", "{display_phone(&p.phone)}" }
                            }
                        }
                        div { class: "info-row",
                            span { style: "color:#10B981;margin-top:2px;", UiIcon { icon: Icon::ShieldCheck, size: 17 } }
                            div {
                                p { class: "info-label", "Status" }
                                if p.is_active {
                                    span { class: "badge badge-ok", "Aktif" }
                                } else {
                                    span { class: "badge badge-warn", "Belum Aktif" }
                                }
                            }
                        }
                    } else {
                        div { class: "alert alert-info", style: "margin-bottom:0;",
                            UiIcon { icon: Icon::Info, size: 17 }
                            span { "Puskesmas induk belum ditetapkan." }
                        }
                    }
                }

                // Kelurahan Mitra Card
                div { class: "glass-card",
                    div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                        div { class: "chart-icon-pill pill-blue",
                            UiIcon { icon: Icon::MapPin, size: 20 }
                        }
                        div {
                            h4 { class: "card-title", style: "font-size:16px;", "Kelurahan Mitra" }
                            p { class: "card-sub", "Kelurahan tempat kader bertugas." }
                        }
                    }

                    if let Some(k) = kelurahan {
                        div { class: "info-row",
                            span { style: "color:#2563eb;margin-top:2px;", UiIcon { icon: Icon::Community, size: 17 } }
                            div {
                                p { class: "info-label", "Nama Kelurahan" }
                                p { class: "info-value", "{k.name}" }
                                p { class: "cell-sub", "{text_or_dash(k.organization.as_deref())}" }
                            }
                        }
                        div { class: "info-row",
                            span { style: "color:#2563eb;margin-top:2px;", UiIcon { icon: Icon::MapPin, size: 17 } }
                            div {
                                p { class: "info-label", "Alamat" }
                                p { class: "info-value", style: "font-weight:500;", "{text_or_dash(k.address.as_deref())}" }
                            }
                        }
                        div { class: "info-row",
                            span { style: "color:#2563eb;margin-top:2px;", UiIcon { icon: Icon::Phone, size: 17 } }
                            div {
                                p { class: "info-label", "Kontak" }
                                p { class: "info-value", style: "font-weight:500;", "{display_phone(&k.phone)}" }
                            }
                        }
                        if let Some(area) = profile.as_ref().and_then(|p| p.area()) {
                            div { class: "info-row",
                                span { style: "color:#2563eb;margin-top:2px;", UiIcon { icon: Icon::ShieldCheck, size: 17 } }
                                div {
                                    p { class: "info-label", "Wilayah Tugas" }
                                    p { class: "info-value", style: "font-weight:500;", "{area}" }
                                }
                            }
                        }
                    } else {
                        div { class: "alert alert-warn", style: "margin-bottom:0;",
                            UiIcon { icon: Icon::Alert, size: 17 }
                            span { "Kelurahan mitra belum ditemukan. Hubungi admin untuk mengatur relasi." }
                        }
                    }
                }
            }
        },
    }
}

#[component]
pub fn PuskesmasInfo() -> Element {
    let ctx = use_context::<AppContext>();
    let token = ctx.token().unwrap_or_default();
    let supervisor = ctx.profile.cloned().and_then(|p| p.supervisor_id);

    let data = use_resource(move || {
        let client = ctx.client.clone();
        let token = token.clone();
        async move {
            match supervisor {
                Some(id) => client
                    .profile(&token, id)
                    .await
                    .map_err(|e| e.user_message()),
                None => Ok(None),
            }
        }
    });

    match data.cloned() {
        None => rsx! { Loading {} },
        Some(Err(message)) => rsx! { ErrorBox { message } },
        Some(Ok(None)) => rsx! {
            div { class: "glass-card",
                div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                    div { class: "stat-icon-box", UiIcon { icon: Icon::Hospital, size: 22 } }
                    div {
                        h3 { class: "card-title", "Puskesmas Induk" }
                        p { class: "card-sub", "Informasi puskesmas yang menaungi wilayah Anda." }
                    }
                }
                div { class: "alert alert-warn", style: "margin-bottom:0;",
                    UiIcon { icon: Icon::Alert, size: 18 }
                    span { "Akun Anda belum terhubung dengan puskesmas mana pun. Hubungi admin untuk mengatur relasi." }
                }
            }
        },
        Some(Ok(Some(p))) => rsx! {
            div { class: "glass-card",
                div { class: "card-head", style: "justify-content:flex-start;align-items:center;",
                    div { class: "stat-icon-box", UiIcon { icon: Icon::Hospital, size: 22 } }
                    div {
                        h3 { class: "card-title", "Puskesmas Induk" }
                        p { class: "card-sub", "Informasi puskesmas yang menaungi wilayah kerja Anda." }
                    }
                }

                div { class: "grid-2",
                    div {
                        p { class: "info-label", style: "text-transform:uppercase;letter-spacing:.06em;", "Nama Puskesmas" }
                        h4 { style: "margin:4px 0 4px;font-size:22px;font-weight:800;color:#1f2937;", "{p.name}" }
                        p { class: "cell-sub", "{text_or_dash(p.organization.as_deref())}" }
                    }
                    div {
                        p { class: "info-label", style: "text-transform:uppercase;letter-spacing:.06em;", "Kontak & Status" }
                        div { style: "display:flex;align-items:center;gap:8px;margin:6px 0 8px;",
                            span { style: "color:#6b7280;", UiIcon { icon: Icon::Phone, size: 16 } }
                            span { style: "font-weight:600;color:#1f2937;", "{display_phone(&p.phone)}" }
                        }
                        div { style: "display:flex;align-items:center;gap:8px;",
                            span { style: "color:#6b7280;", UiIcon { icon: Icon::ShieldCheck, size: 16 } }
                            span { style: "font-size:13px;color:#4b5563;", "Status Akun:" }
                            if p.is_active {
                                span { class: "badge badge-ok", "Aktif" }
                            } else {
                                span { class: "badge badge-warn", "Belum Aktif" }
                            }
                        }
                    }
                    div { class: "span-12", style: "grid-column:1 / -1;",
                        p { class: "info-label", style: "text-transform:uppercase;letter-spacing:.06em;", "Alamat" }
                        div { style: "display:flex;align-items:flex-start;gap:8px;margin-top:4px;",
                            span { style: "color:#6b7280;margin-top:2px;", UiIcon { icon: Icon::MapPin, size: 16 } }
                            p { style: "margin:0;color:#1f2937;", "{text_or_dash(p.address.as_deref())}" }
                        }
                        if let Some(notes) = p.notes.clone().filter(|n| !n.trim().is_empty()) {
                            p { class: "cell-sub", style: "margin-top:8px;", "Catatan: {notes}" }
                        }
                    }
                }
            }
        },
    }
}
