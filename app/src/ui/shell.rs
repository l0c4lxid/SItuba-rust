use dioxus::prelude::*;
use situba_core::auth::display_phone;
use situba_core::{Role, BUCKET_AVATARS};
use uuid::Uuid;

use crate::state::AppContext;
use crate::ui::components::{initials, today_chip_id};
use crate::ui::dashboard::Dashboard;
use crate::ui::icons::{situba_logo_src, Icon, UiIcon};
use crate::ui::info::MitraInfo;
use crate::ui::management::{
    KaderDetail, KaderList, KelurahanBinaanDetail, KelurahanBinaanList, UserDetail, UserManagement,
};
use crate::ui::materials::Materials;
use crate::ui::news::{NewsDetail, NewsForm, NewsList};
use crate::ui::partnerships::{KelurahanPuskesmasMitra, PartnershipEdit, PartnershipList};
use crate::ui::profile::ProfileView;
use crate::ui::screenings::{ScreeningDetail, ScreeningEdit, ScreeningForm, ScreeningList};
use crate::ui::swal::SwalAlertModal;

const PTR_JS: &str = include_str!("../../assets/situba-ptr.js");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    Screenings,
    NewScreening,
    Detail(Uuid),
    Edit(Uuid),
    Kaders,
    KaderDetail(Uuid),
    KelurahanBinaan,
    KelurahanDetail(Uuid),
    Users,
    UserDetail(Uuid),
    Partnerships,
    PartnershipEdit(Uuid),
    Materials,
    News,
    NewsCreate,
    NewsEdit(Uuid),
    NewsDetail(Uuid),
    Puskesmas,
    Mitra,
    Profile,
}

#[component]
pub fn Shell() -> Element {
    let ctx = use_context::<AppContext>();
    let screen = use_signal(|| Screen::Dashboard);
    let mut refresh_nonce = use_signal(|| 0u64);
    let mut sidebar_open = use_signal(|| false);
    let mut profile_menu_open = use_signal(|| false);
    let mut mobile_menu_open = use_signal(|| false);

    use_effect(move || {
        let cur = screen();
        let disable_ptr = matches!(
            cur,
            Screen::NewScreening | Screen::Edit(_) | Screen::NewsCreate | Screen::NewsEdit(_)
        );
        spawn(async move {
            let js = format!(
                "window.scrollTo(0, 0); window.__situbaPtrDisabled = {};",
                if disable_ptr { "true" } else { "false" }
            );
            let _ = document::eval(&js).await;
        });
    });

    let ptr_ctx = ctx.clone();
    use_future(move || {
        let ctx_inner = ptr_ctx.clone();
        async move {
            let mut eval = document::eval(PTR_JS);
            while let Ok(msg) = eval.recv::<String>().await {
                if msg == "refresh" {
                    refresh_nonce.set(refresh_nonce().wrapping_add(1));
                    if let (Some(token), Some(prof)) =
                        (ctx_inner.token(), ctx_inner.profile.cloned())
                    {
                        if let Ok(Some(fresh)) = ctx_inner.client.profile(&token, prof.id).await {
                            if fresh.is_active {
                                ctx_inner.set_profile(fresh);
                            }
                        }
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(450)).await;
                    let _ = document::eval("window.__situbaPtrDone && window.__situbaPtrDone();")
                        .await;
                }
            }
        }
    });

    let profile = ctx.profile.cloned();
    let role = profile.as_ref().map(|p| p.role).unwrap_or(Role::Kader);
    let notice = ctx.notice.cloned();
    let (title, subtitle) = screen_info(screen(), role);

    let notice_signal = ctx.notice;
    let logout_ctx_side = ctx.clone();
    let logout_ctx_menu = ctx.clone();
    let logout_ctx_sheet = ctx.clone();

    let navigate = move |target: Screen| {
        let mut s = screen;
        let mut sb = sidebar_open;
        let mut pm = profile_menu_open;
        let mut mm = mobile_menu_open;
        s.set(target);
        sb.set(false);
        pm.set(false);
        mm.set(false);
    };

    let profile_label = if role == Role::Pemda {
        "Profil Pemda"
    } else {
        "Profil Saya"
    };

    let user_name = profile
        .as_ref()
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Pengguna".to_string());
    let short_name: String = user_name
        .split_whitespace()
        .take(2)
        .collect::<Vec<_>>()
        .join(" ");
    let user_phone = profile
        .as_ref()
        .map(|p| display_phone(&p.phone))
        .unwrap_or_default();
    let avatar_url = profile
        .as_ref()
        .and_then(|p| p.avatar_path.as_deref())
        .filter(|p| !p.trim().is_empty())
        .map(|p| ctx.client.public_object_url(BUCKET_AVATARS, p));

    rsx! {
        div { class: "app-shell",
            if sidebar_open() {
                div {
                    class: "sidenav-backdrop is-open",
                    onclick: move |_| sidebar_open.set(false),
                }
            }

            aside {
                class: if sidebar_open() { "glass-panel sidenav is-open" } else { "glass-panel sidenav" },
                "aria-label": "Navigasi utama",

                div { class: "sidenav-brand-wrap",
                    button {
                        class: "sidenav-brand",
                        r#type: "button",
                        onclick: move |_| navigate(Screen::Dashboard),
                        div { class: "sidenav-logo-badge",
                            img { src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                        }
                        div {
                            div { class: "sidenav-brand-title", "SITUBA" }
                            div { class: "sidenav-brand-sub", "Dashboard" }
                        }
                    }
                    button {
                        class: "sidenav-close-btn",
                        r#type: "button",
                        "aria-label": "Tutup navigasi",
                        onclick: move |_| sidebar_open.set(false),
                        UiIcon { icon: Icon::Close, size: 18 }
                    }
                }

                hr { class: "sidenav-sep" }

                div { class: "sidenav-scroll",
                    nav { class: "sidenav-list",
                        NavItem {
                            label: "Dashboard".to_string(),
                            icon: Icon::Dashboard,
                            active: matches!(screen(), Screen::Dashboard),
                            onclick: move |_| navigate(Screen::Dashboard),
                        }

                        match role {
                            Role::Kader => rsx! {
                                NavItem {
                                    label: "Mitra".to_string(),
                                    icon: Icon::HandHeart,
                                    active: matches!(screen(), Screen::Mitra),
                                    onclick: move |_| navigate(Screen::Mitra),
                                }
                                NavItem {
                                    label: "Skrining".to_string(),
                                    icon: Icon::Stethoscope,
                                    active: matches!(
                                        screen(),
                                        Screen::Screenings | Screen::NewScreening | Screen::Detail(_) | Screen::Edit(_)
                                    ),
                                    onclick: move |_| navigate(Screen::Screenings),
                                }
                            },
                            Role::Puskesmas => rsx! {
                                NavItem {
                                    label: "Kelurahan Binaan".to_string(),
                                    icon: Icon::Community,
                                    active: matches!(
                                        screen(),
                                        Screen::KelurahanBinaan | Screen::KelurahanDetail(_)
                                    ),
                                    onclick: move |_| navigate(Screen::KelurahanBinaan),
                                }
                                NavItem {
                                    label: "Data Kader".to_string(),
                                    icon: Icon::Group,
                                    active: matches!(screen(), Screen::Kaders | Screen::KaderDetail(_)),
                                    onclick: move |_| navigate(Screen::Kaders),
                                }
                                NavItem {
                                    label: "Skrining".to_string(),
                                    icon: Icon::Stethoscope,
                                    active: matches!(
                                        screen(),
                                        Screen::Screenings | Screen::Detail(_) | Screen::Edit(_)
                                    ),
                                    onclick: move |_| navigate(Screen::Screenings),
                                }
                            },
                            Role::Kelurahan => rsx! {
                                NavItem {
                                    label: "Puskesmas Mitra".to_string(),
                                    icon: Icon::Hospital,
                                    active: matches!(screen(), Screen::Puskesmas),
                                    onclick: move |_| navigate(Screen::Puskesmas),
                                }
                                NavItem {
                                    label: "Data Kader".to_string(),
                                    icon: Icon::Group,
                                    active: matches!(screen(), Screen::Kaders | Screen::KaderDetail(_)),
                                    onclick: move |_| navigate(Screen::Kaders),
                                }
                                NavItem {
                                    label: "Skrining".to_string(),
                                    icon: Icon::Stethoscope,
                                    active: matches!(
                                        screen(),
                                        Screen::Screenings | Screen::Detail(_) | Screen::Edit(_)
                                    ),
                                    onclick: move |_| navigate(Screen::Screenings),
                                }
                            },
                            Role::Pemda => rsx! {
                                NavItem {
                                    label: "Verifikasi Pengguna".to_string(),
                                    icon: Icon::ShieldUser,
                                    active: matches!(screen(), Screen::Users | Screen::UserDetail(_)),
                                    onclick: move |_| navigate(Screen::Users),
                                }
                                NavItem {
                                    label: "Kemitraan Wilayah".to_string(),
                                    icon: Icon::GitMerge,
                                    active: matches!(
                                        screen(),
                                        Screen::Partnerships | Screen::PartnershipEdit(_)
                                    ),
                                    onclick: move |_| navigate(Screen::Partnerships),
                                }
                                NavItem {
                                    label: "Skrining".to_string(),
                                    icon: Icon::Stethoscope,
                                    active: matches!(
                                        screen(),
                                        Screen::Screenings | Screen::Detail(_) | Screen::Edit(_)
                                    ),
                                    onclick: move |_| navigate(Screen::Screenings),
                                }
                            },
                        }

                        NavItem {
                            label: "Materi".to_string(),
                            icon: Icon::BookOpen,
                            active: matches!(screen(), Screen::Materials),
                            onclick: move |_| navigate(Screen::Materials),
                        }

                        NavItem {
                            label: if role == Role::Pemda {
                                "Semua Berita".to_string()
                            } else {
                                "Berita".to_string()
                            },
                            icon: Icon::Newspaper,
                            active: matches!(
                                screen(),
                                Screen::News
                                    | Screen::NewsCreate
                                    | Screen::NewsEdit(_)
                                    | Screen::NewsDetail(_)
                            ),
                            onclick: move |_| navigate(Screen::News),
                        }

                        div { class: "sidenav-section-label", "Akun" }

                        NavItem {
                            label: profile_label.to_string(),
                            icon: Icon::UserSettings,
                            active: matches!(screen(), Screen::Profile),
                            onclick: move |_| navigate(Screen::Profile),
                        }

                        button {
                            class: "sidenav-link sidenav-logout",
                            r#type: "button",
                            onclick: move |_| {
                                let ctx = logout_ctx_side.clone();
                                spawn(async move {
                                    if let Some(token) = ctx.token() {
                                        let _ = ctx.client.sign_out(&token).await;
                                    }
                                    ctx.sign_out_local();
                                });
                            },
                            span { class: "sidenav-icon",
                                UiIcon { icon: Icon::Logout, size: 17 }
                            }
                            span { "Keluar" }
                        }
                    }
                }
            }

            main { class: "main-wrap",
                header { class: "glass-panel topbar-glass",
                    div { class: "topbar-left",
                        button {
                            class: "topbar-menu-btn",
                            r#type: "button",
                            "aria-label": "Buka menu",
                            onclick: move |_| sidebar_open.set(!sidebar_open()),
                            UiIcon { icon: Icon::Menu, size: 20 }
                        }
                        if let Some(back_target) = parent_screen(screen()) {
                            button {
                                class: "mobile-back-btn",
                                r#type: "button",
                                "aria-label": "Kembali",
                                onclick: move |_| navigate(back_target),
                                UiIcon { icon: Icon::ArrowLeft, size: 20 }
                            }
                        } else {
                            button {
                                class: "mobile-brand-chip",
                                r#type: "button",
                                "aria-label": "Beranda",
                                onclick: move |_| navigate(Screen::Dashboard),
                                img { src: "{situba_logo_src()}", alt: "SITUBA" }
                            }
                        }
                        div { class: "topbar-headings",
                            h1 { class: "topbar-title", "{title}" }
                            p { class: "topbar-sub", "{subtitle}" }
                        }
                    }

                    div { class: "topbar-right",
                        div { class: "date-chip",
                            UiIcon { icon: Icon::Calendar, size: 15 }
                            span { "{today_chip_id()}" }
                        }

                        if profile_menu_open() {
                            div {
                                class: "dropdown-backdrop",
                                onclick: move |_| profile_menu_open.set(false),
                            }
                        }

                        button {
                            class: "profile-trigger",
                            r#type: "button",
                            "aria-expanded": if profile_menu_open() { "true" } else { "false" },
                            onclick: move |_| profile_menu_open.set(!profile_menu_open()),
                            if let Some(ref url) = avatar_url {
                                img { class: "avatar-sm", src: "{url}", alt: "{user_name}" }
                            } else {
                                div { class: "avatar-sm", "{initials(&user_name)}" }
                            }
                            div { class: "profile-meta",
                                span { class: "profile-name", "{short_name}" }
                                span { class: "profile-role", "{role.label()}" }
                            }
                            span { class: "profile-chevron",
                                UiIcon { icon: Icon::ChevronDown, size: 16 }
                            }
                        }

                        if profile_menu_open() {
                            div { class: "profile-dropdown",
                                div { class: "dropdown-head",
                                    p { class: "dropdown-head-name", "{user_name}" }
                                    p { class: "dropdown-head-sub", "{user_phone} · {role.label()}" }
                                }
                                div { class: "dropdown-body",
                                    button {
                                        class: "dropdown-item",
                                        r#type: "button",
                                        onclick: move |_| navigate(Screen::Profile),
                                        UiIcon { icon: Icon::UserSettings, size: 17 }
                                        span { "{profile_label}" }
                                    }
                                }
                                div { class: "dropdown-foot",
                                    button {
                                        class: "dropdown-item dropdown-item-danger",
                                        r#type: "button",
                                        onclick: move |_| {
                                            let ctx = logout_ctx_menu.clone();
                                            spawn(async move {
                                                if let Some(token) = ctx.token() {
                                                    let _ = ctx.client.sign_out(&token).await;
                                                }
                                                ctx.sign_out_local();
                                            });
                                        },
                                        UiIcon { icon: Icon::Logout, size: 17 }
                                        span { "Keluar" }
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "content-body",
                    div { key: "ptr-{refresh_nonce()}",
                        match screen() {
                            Screen::Dashboard => rsx! { Dashboard { nav: screen } },
                            Screen::Screenings => rsx! { ScreeningList { nav: screen } },
                            Screen::NewScreening => rsx! {
                                ScreeningForm {
                                    nav: screen,
                                    existing: None,
                                }
                            },
                            Screen::Detail(id) => rsx! {
                                ScreeningDetail { key: "{id}", id, nav: screen }
                            },
                            Screen::Edit(id) => rsx! {
                                ScreeningEdit { key: "edit-{id}", id, nav: screen }
                            },
                            Screen::Kaders => rsx! { KaderList { nav: screen } },
                            Screen::KaderDetail(id) => rsx! {
                                KaderDetail { key: "kader-{id}", kader_id: id, nav: screen }
                            },
                            Screen::KelurahanBinaan => rsx! { KelurahanBinaanList { nav: screen } },
                            Screen::KelurahanDetail(id) => rsx! {
                                KelurahanBinaanDetail { key: "kel-{id}", kelurahan_id: id, nav: screen }
                            },
                            Screen::Users => rsx! { UserManagement { nav: screen } },
                            Screen::UserDetail(id) => rsx! {
                                UserDetail { key: "user-{id}", user_id: id, nav: screen }
                            },
                            Screen::Partnerships => rsx! { PartnershipList { nav: screen } },
                            Screen::PartnershipEdit(id) => rsx! {
                                PartnershipEdit { key: "partner-{id}", kelurahan_id: id, nav: screen }
                            },
                            Screen::Materials => rsx! { Materials {} },
                            Screen::News => rsx! { NewsList { nav: screen } },
                            Screen::NewsCreate => rsx! { NewsForm { nav: screen, existing_id: None } },
                            Screen::NewsEdit(id) => rsx! {
                                NewsForm { key: "news-edit-{id}", nav: screen, existing_id: Some(id) }
                            },
                            Screen::NewsDetail(id) => rsx! {
                                NewsDetail { key: "news-{id}", id, nav: screen }
                            },
                            Screen::Puskesmas => rsx! { KelurahanPuskesmasMitra {} },
                            Screen::Mitra => rsx! { MitraInfo {} },
                            Screen::Profile => rsx! { ProfileView {} },
                        }
                    }
                }

                footer { class: "soft-footer",
                    "© 2026 SITUBA Dashboard. All rights reserved."
                }
            }

            if let Some(message) = notice {
                SwalAlertModal {
                    message,
                    on_close: move |_| {
                        let mut signal = notice_signal;
                        signal.set(None);
                    },
                }
            }

            if mobile_menu_open() {
                div {
                    class: "mobile-sheet-backdrop",
                    onclick: move |_| mobile_menu_open.set(false),
                }
                div {
                    class: "mobile-sheet",
                    role: "dialog",
                    "aria-modal": "true",
                    "aria-label": "Menu SITUBA",
                    div { class: "mobile-sheet-handle" }
                    div { class: "mobile-sheet-head",
                        div { class: "mobile-sheet-user",
                            if let Some(ref url) = avatar_url {
                                img { class: "avatar-sm", src: "{url}", alt: "{user_name}" }
                            } else {
                                div { class: "avatar-sm", "{initials(&user_name)}" }
                            }
                            div { class: "mobile-sheet-user-meta",
                                div { class: "mobile-sheet-name", "{user_name}" }
                                div { class: "mobile-sheet-sub", "{user_phone} · {role.label()}" }
                            }
                        }
                        button {
                            class: "mobile-sheet-close",
                            r#type: "button",
                            "aria-label": "Tutup menu",
                            onclick: move |_| mobile_menu_open.set(false),
                            UiIcon { icon: Icon::Close, size: 18 }
                        }
                    }

                    div { class: "mobile-sheet-grid",
                        match role {
                            Role::Kader => rsx! {
                                SheetTile {
                                    label: "Skrining Baru".to_string(),
                                    icon: Icon::AddCircle,
                                    active: matches!(screen(), Screen::NewScreening),
                                    cta: true,
                                    onclick: move |_| navigate(Screen::NewScreening),
                                }
                                SheetTile {
                                    label: "Mitra Wilayah".to_string(),
                                    icon: Icon::HandHeart,
                                    active: matches!(screen(), Screen::Mitra),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::Mitra),
                                }
                                SheetTile {
                                    label: profile_label.to_string(),
                                    icon: Icon::UserSettings,
                                    active: matches!(screen(), Screen::Profile),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::Profile),
                                }
                            },
                            Role::Puskesmas => rsx! {
                                SheetTile {
                                    label: "Kelurahan Binaan".to_string(),
                                    icon: Icon::Community,
                                    active: matches!(screen(), Screen::KelurahanBinaan | Screen::KelurahanDetail(_)),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::KelurahanBinaan),
                                }
                                SheetTile {
                                    label: "Berita & Testimoni".to_string(),
                                    icon: Icon::Newspaper,
                                    active: matches!(screen(), Screen::News | Screen::NewsCreate | Screen::NewsEdit(_) | Screen::NewsDetail(_)),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::News),
                                }
                                SheetTile {
                                    label: profile_label.to_string(),
                                    icon: Icon::UserSettings,
                                    active: matches!(screen(), Screen::Profile),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::Profile),
                                }
                            },
                            Role::Kelurahan => rsx! {
                                SheetTile {
                                    label: "Puskesmas Mitra".to_string(),
                                    icon: Icon::Hospital,
                                    active: matches!(screen(), Screen::Puskesmas),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::Puskesmas),
                                }
                                SheetTile {
                                    label: "Berita & Testimoni".to_string(),
                                    icon: Icon::Newspaper,
                                    active: matches!(screen(), Screen::News | Screen::NewsCreate | Screen::NewsEdit(_) | Screen::NewsDetail(_)),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::News),
                                }
                                SheetTile {
                                    label: profile_label.to_string(),
                                    icon: Icon::UserSettings,
                                    active: matches!(screen(), Screen::Profile),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::Profile),
                                }
                            },
                            Role::Pemda => rsx! {
                                SheetTile {
                                    label: "Kemitraan Wilayah".to_string(),
                                    icon: Icon::GitMerge,
                                    active: matches!(screen(), Screen::Partnerships | Screen::PartnershipEdit(_)),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::Partnerships),
                                }
                                SheetTile {
                                    label: "Semua Berita".to_string(),
                                    icon: Icon::Newspaper,
                                    active: matches!(screen(), Screen::News | Screen::NewsCreate | Screen::NewsEdit(_) | Screen::NewsDetail(_)),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::News),
                                }
                                SheetTile {
                                    label: profile_label.to_string(),
                                    icon: Icon::UserSettings,
                                    active: matches!(screen(), Screen::Profile),
                                    cta: false,
                                    onclick: move |_| navigate(Screen::Profile),
                                }
                            },
                        }
                    }

                    button {
                        class: "mobile-sheet-logout",
                        r#type: "button",
                        onclick: move |_| {
                            mobile_menu_open.set(false);
                            let ctx = logout_ctx_sheet.clone();
                            spawn(async move {
                                if let Some(token) = ctx.token() {
                                    let _ = ctx.client.sign_out(&token).await;
                                }
                                ctx.sign_out_local();
                            });
                        },
                        UiIcon { icon: Icon::Logout, size: 17 }
                        span { "Keluar dari Akun" }
                    }
                }
            }

            nav { class: "bottom-nav", "aria-label": "Navigasi bawah",
                BottomNavItem {
                    label: "Beranda".to_string(),
                    icon: Icon::Dashboard,
                    active: !mobile_menu_open() && matches!(screen(), Screen::Dashboard),
                    onclick: move |_| navigate(Screen::Dashboard),
                }
                match role {
                    Role::Kader => rsx! {
                        BottomNavItem {
                            label: "Skrining".to_string(),
                            icon: Icon::Stethoscope,
                            active: !mobile_menu_open() && matches!(
                                screen(),
                                Screen::Screenings | Screen::NewScreening | Screen::Detail(_) | Screen::Edit(_)
                            ),
                            onclick: move |_| navigate(Screen::Screenings),
                        }
                        BottomNavItem {
                            label: "Materi".to_string(),
                            icon: Icon::BookOpen,
                            active: !mobile_menu_open() && matches!(screen(), Screen::Materials),
                            onclick: move |_| navigate(Screen::Materials),
                        }
                        BottomNavItem {
                            label: "Berita".to_string(),
                            icon: Icon::Newspaper,
                            active: !mobile_menu_open() && matches!(
                                screen(),
                                Screen::News | Screen::NewsCreate | Screen::NewsEdit(_) | Screen::NewsDetail(_)
                            ),
                            onclick: move |_| navigate(Screen::News),
                        }
                        BottomNavItem {
                            label: "Menu".to_string(),
                            icon: Icon::Menu,
                            active: mobile_menu_open() || matches!(screen(), Screen::Mitra | Screen::Profile),
                            onclick: move |_| {
                                profile_menu_open.set(false);
                                mobile_menu_open.set(!mobile_menu_open());
                            },
                        }
                    },
                    Role::Puskesmas => rsx! {
                        BottomNavItem {
                            label: "Skrining".to_string(),
                            icon: Icon::Stethoscope,
                            active: !mobile_menu_open() && matches!(
                                screen(),
                                Screen::Screenings | Screen::Detail(_) | Screen::Edit(_)
                            ),
                            onclick: move |_| navigate(Screen::Screenings),
                        }
                        BottomNavItem {
                            label: "Kader".to_string(),
                            icon: Icon::Group,
                            active: !mobile_menu_open() && matches!(screen(), Screen::Kaders | Screen::KaderDetail(_)),
                            onclick: move |_| navigate(Screen::Kaders),
                        }
                        BottomNavItem {
                            label: "Materi".to_string(),
                            icon: Icon::BookOpen,
                            active: !mobile_menu_open() && matches!(screen(), Screen::Materials),
                            onclick: move |_| navigate(Screen::Materials),
                        }
                        BottomNavItem {
                            label: "Menu".to_string(),
                            icon: Icon::Menu,
                            active: mobile_menu_open() || matches!(
                                screen(),
                                Screen::KelurahanBinaan
                                    | Screen::KelurahanDetail(_)
                                    | Screen::News
                                    | Screen::NewsCreate
                                    | Screen::NewsEdit(_)
                                    | Screen::NewsDetail(_)
                                    | Screen::Profile
                            ),
                            onclick: move |_| {
                                profile_menu_open.set(false);
                                mobile_menu_open.set(!mobile_menu_open());
                            },
                        }
                    },
                    Role::Kelurahan => rsx! {
                        BottomNavItem {
                            label: "Skrining".to_string(),
                            icon: Icon::Stethoscope,
                            active: !mobile_menu_open() && matches!(
                                screen(),
                                Screen::Screenings | Screen::Detail(_) | Screen::Edit(_)
                            ),
                            onclick: move |_| navigate(Screen::Screenings),
                        }
                        BottomNavItem {
                            label: "Kader".to_string(),
                            icon: Icon::Group,
                            active: !mobile_menu_open() && matches!(screen(), Screen::Kaders | Screen::KaderDetail(_)),
                            onclick: move |_| navigate(Screen::Kaders),
                        }
                        BottomNavItem {
                            label: "Materi".to_string(),
                            icon: Icon::BookOpen,
                            active: !mobile_menu_open() && matches!(screen(), Screen::Materials),
                            onclick: move |_| navigate(Screen::Materials),
                        }
                        BottomNavItem {
                            label: "Menu".to_string(),
                            icon: Icon::Menu,
                            active: mobile_menu_open() || matches!(
                                screen(),
                                Screen::Puskesmas
                                    | Screen::News
                                    | Screen::NewsCreate
                                    | Screen::NewsEdit(_)
                                    | Screen::NewsDetail(_)
                                    | Screen::Profile
                            ),
                            onclick: move |_| {
                                profile_menu_open.set(false);
                                mobile_menu_open.set(!mobile_menu_open());
                            },
                        }
                    },
                    Role::Pemda => rsx! {
                        BottomNavItem {
                            label: "Skrining".to_string(),
                            icon: Icon::Stethoscope,
                            active: !mobile_menu_open() && matches!(
                                screen(),
                                Screen::Screenings | Screen::Detail(_) | Screen::Edit(_)
                            ),
                            onclick: move |_| navigate(Screen::Screenings),
                        }
                        BottomNavItem {
                            label: "Pengguna".to_string(),
                            icon: Icon::ShieldUser,
                            active: !mobile_menu_open() && matches!(screen(), Screen::Users | Screen::UserDetail(_)),
                            onclick: move |_| navigate(Screen::Users),
                        }
                        BottomNavItem {
                            label: "Materi".to_string(),
                            icon: Icon::BookOpen,
                            active: !mobile_menu_open() && matches!(screen(), Screen::Materials),
                            onclick: move |_| navigate(Screen::Materials),
                        }
                        BottomNavItem {
                            label: "Menu".to_string(),
                            icon: Icon::Menu,
                            active: mobile_menu_open() || matches!(
                                screen(),
                                Screen::Partnerships
                                    | Screen::PartnershipEdit(_)
                                    | Screen::News
                                    | Screen::NewsCreate
                                    | Screen::NewsEdit(_)
                                    | Screen::NewsDetail(_)
                                    | Screen::Profile
                            ),
                            onclick: move |_| {
                                profile_menu_open.set(false);
                                mobile_menu_open.set(!mobile_menu_open());
                            },
                        }
                    },
                }
            }
        }
    }
}

#[component]
fn NavItem(
    label: String,
    icon: Icon,
    active: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: if active { "sidenav-link active" } else { "sidenav-link" },
            r#type: "button",
            "aria-current": if active { "page" } else { "" },
            onclick: move |e| onclick.call(e),
            span { class: "sidenav-icon",
                UiIcon { icon, size: 17 }
            }
            span { "{label}" }
            if active {
                span { class: "sidenav-dot" }
            }
        }
    }
}

#[component]
fn BottomNavItem(
    label: String,
    icon: Icon,
    active: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: if active { "bottom-nav-item active" } else { "bottom-nav-item" },
            r#type: "button",
            "aria-current": if active { "page" } else { "" },
            onclick: move |e| onclick.call(e),
            span { class: "bottom-nav-pill",
                UiIcon { icon, size: 21 }
            }
            span { class: "bottom-nav-label", "{label}" }
        }
    }
}

#[component]
fn SheetTile(
    label: String,
    icon: Icon,
    active: bool,
    cta: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let cls = match (active, cta) {
        (true, _) => "mobile-sheet-tile active",
        (false, true) => "mobile-sheet-tile tile-cta",
        (false, false) => "mobile-sheet-tile",
    };
    rsx! {
        button {
            class: "{cls}",
            r#type: "button",
            onclick: move |e| onclick.call(e),
            span { class: "mobile-sheet-tile-icon",
                UiIcon { icon, size: 20 }
            }
            span { class: "mobile-sheet-tile-label", "{label}" }
        }
    }
}

fn parent_screen(screen: Screen) -> Option<Screen> {
    match screen {
        Screen::NewScreening | Screen::Detail(_) | Screen::Edit(_) => Some(Screen::Screenings),
        Screen::KaderDetail(_) => Some(Screen::Kaders),
        Screen::KelurahanDetail(_) => Some(Screen::KelurahanBinaan),
        Screen::UserDetail(_) => Some(Screen::Users),
        Screen::PartnershipEdit(_) => Some(Screen::Partnerships),
        Screen::NewsCreate | Screen::NewsEdit(_) | Screen::NewsDetail(_) => Some(Screen::News),
        _ => None,
    }
}

fn screen_info(screen: Screen, role: Role) -> (&'static str, &'static str) {
    match screen {
        Screen::Dashboard => match role {
            Role::Kader => ("Dashboard", "Ringkasan Layanan SITUBA · Aktivitas Kader"),
            Role::Puskesmas => ("Dashboard", "Pemantauan kader, kelurahan, dan skrining"),
            Role::Kelurahan => ("Dashboard", "Pemantauan wilayah kelurahan dan kader"),
            Role::Pemda => ("Dashboard", "Pemantauan skrining dan pengguna lintas wilayah"),
        },
        Screen::Screenings => ("Skrining", "Cari, tinjau, dan ekspor catatan pasien"),
        Screen::NewScreening => ("Skrining Baru", "Catat identitas dan jawaban skrining"),
        Screen::Detail(_) => ("Detail Skrining", "Riwayat jawaban dan identitas pasien"),
        Screen::Edit(_) => ("Ubah Skrining", "Perbarui data skrining pasien"),
        Screen::Kaders => ("Data Kader", "Pantau, ekspor Excel, dan kelola status aktif kader binaan"),
        Screen::KaderDetail(_) => ("Detail Kader", "Profil kader dan riwayat skrining yang dicatat"),
        Screen::KelurahanBinaan => ("Kelurahan Binaan", "Daftar kelurahan mitra dan permohonan binaan puskesmas"),
        Screen::KelurahanDetail(_) => ("Detail Kelurahan Binaan", "Statistik RW/RT dan skrining wilayah kelurahan"),
        Screen::Users => ("Verifikasi Pengguna", "Kelola status aktif dan aktivasi massal pengguna"),
        Screen::UserDetail(_) => ("Detail & Ubah Pengguna", "Perbarui profil, peran wilayah, dan status pengguna"),
        Screen::Partnerships => ("Kemitraan Wilayah", "Setujui permohonan dan atur pembinaan kelurahan oleh puskesmas"),
        Screen::PartnershipEdit(_) => ("Atur Puskesmas Pembina", "Pilih atau lepaskan puskesmas pembina untuk kelurahan"),
        Screen::Materials => ("Materi Edukasi", "Buku panduan kader dan lembar balik TBC"),
        Screen::News => ("Berita & Testimoni", "Informasi kegiatan lapangan dan publikasi resmi SITUBA"),
        Screen::NewsCreate => ("Tulis Berita Baru", "Buat berita kegiatan atau testimoni lapangan"),
        Screen::NewsEdit(_) => ("Ubah Berita", "Perbarui isi atau gambar sampul berita"),
        Screen::NewsDetail(_) => ("Detail Berita", "Tinjau dan publikasikan berita atau testimoni"),
        Screen::Puskesmas => ("Puskesmas Mitra", "Ajukan atau lihat kemitraan puskesmas pembina"),
        Screen::Mitra => ("Mitra", "Puskesmas induk dan kelurahan mitra wilayah kerja"),
        Screen::Profile => match role {
            Role::Pemda => ("Profil Pemda", "Data akun dan keamanan akses Pemda"),
            _ => ("Profil Saya", "Data akun dan wilayah kerja"),
        },
    }
}
