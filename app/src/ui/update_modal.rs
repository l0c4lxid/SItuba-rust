use dioxus::prelude::*;
use situba_core::updater::{download_artifact_verified, platform_label};
use situba_core::{UpdateCheckResult, UpdateInfo};
use std::path::PathBuf;

use crate::state::AppContext;
use crate::ui::components::open_url;
use crate::ui::icons::{situba_logo_src, Icon, UiIcon};
use crate::updater::{self, InstallOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
enum InstallPhase {
    Idle,
    Downloading { downloaded: u64, total: Option<u64> },
    Installing,
    Relaunching,
    ReadyToInstall { path: PathBuf, message: String },
    OpenedExternal(String),
    Error(String),
}

#[component]
pub fn MandatoryUpdateModal(info: UpdateInfo) -> Element {
    let ctx = use_context::<AppContext>();
    let mut phase = use_signal(|| InstallPhase::Idle);
    let mut checking = use_signal(|| false);
    let mut check_note = use_signal(|| None::<String>);

    let info_download = info.clone();
    let start_update = move |_| {
        if matches!(
            phase(),
            InstallPhase::Downloading { .. }
                | InstallPhase::Installing
                | InstallPhase::Relaunching
        ) {
            return;
        }

        if let InstallPhase::ReadyToInstall { path, .. } = phase() {
            phase.set(InstallPhase::Installing);
            match updater::apply_downloaded_update(&path) {
                Ok(InstallOutcome::Relaunching) => phase.set(InstallPhase::Relaunching),
                Ok(InstallOutcome::AndroidInstallerLaunched) => {
                    phase.set(InstallPhase::ReadyToInstall {
                        path,
                        message: "Layar pemasangan Android telah dibuka. Jika batal atau belum selesai, tekan Pasang Sekarang.".to_string(),
                    });
                }
                Ok(InstallOutcome::AndroidPermissionNeeded) => {
                    phase.set(InstallPhase::ReadyToInstall {
                        path,
                        message: "Aktifkan izin 'Izinkan dari sumber ini' untuk SITUBA di Pengaturan Android, lalu kembali ke aplikasi ini dan tekan Pasang Sekarang.".to_string(),
                    });
                }
                Ok(InstallOutcome::OpenedInFileManager(opened)) => {
                    phase.set(InstallPhase::OpenedExternal(opened));
                }
                Err(err) => phase.set(InstallPhase::Error(err)),
            }
            return;
        }

        let Some(artifact) = info_download.artifact.clone() else {
            phase.set(InstallPhase::Error(
                "Paket pembaruan otomatis tidak tersedia untuk perangkat ini. Gunakan tautan unduhan manual di bawah.".to_string(),
            ));
            return;
        };

        check_note.set(None);
        phase.set(InstallPhase::Downloading {
            downloaded: 0,
            total: (artifact.size > 0).then_some(artifact.size),
        });

        spawn(async move {
            let dest_dir = match updater::updates_download_dir() {
                Ok(dir) => dir,
                Err(err) => {
                    phase.set(InstallPhase::Error(err));
                    return;
                }
            };
            let dest_path = dest_dir.join(&artifact.filename);
            let mut last_reported_pct: Option<u8> = None;
            let mut last_reported_bytes: u64 = 0;

            let dl_res = download_artifact_verified(&artifact, &dest_path, |progress| {
                let pct = progress.percent();
                let should_update = progress.downloaded == 0
                    || progress.total == Some(progress.downloaded)
                    || pct != last_reported_pct
                    || progress.downloaded.saturating_sub(last_reported_bytes) >= 131_072;
                if should_update {
                    last_reported_pct = pct;
                    last_reported_bytes = progress.downloaded;
                    phase.set(InstallPhase::Downloading {
                        downloaded: progress.downloaded,
                        total: progress.total,
                    });
                }
            })
            .await;

            if let Err(err) = dl_res {
                phase.set(InstallPhase::Error(err));
                return;
            }

            phase.set(InstallPhase::Installing);
            match updater::apply_downloaded_update(&dest_path) {
                Ok(InstallOutcome::Relaunching) => phase.set(InstallPhase::Relaunching),
                Ok(InstallOutcome::AndroidInstallerLaunched) => {
                    phase.set(InstallPhase::ReadyToInstall {
                        path: dest_path,
                        message: "Layar pemasangan Android telah dibuka. Jika batal atau belum selesai, tekan Pasang Sekarang.".to_string(),
                    });
                }
                Ok(InstallOutcome::AndroidPermissionNeeded) => {
                    phase.set(InstallPhase::ReadyToInstall {
                        path: dest_path,
                        message: "Aktifkan izin 'Izinkan dari sumber ini' untuk SITUBA di Pengaturan Android, lalu kembali ke aplikasi ini dan tekan Pasang Sekarang.".to_string(),
                    });
                }
                Ok(InstallOutcome::OpenedInFileManager(opened)) => {
                    phase.set(InstallPhase::OpenedExternal(opened));
                }
                Err(err) => phase.set(InstallPhase::Error(err)),
            }
        });
    };

    let recheck_ctx = ctx.clone();
    let recheck = move |_| {
        if checking() {
            return;
        }
        checking.set(true);
        check_note.set(None);
        let ctx_inner = recheck_ctx.clone();
        spawn(async move {
            match updater::check_and_sync_update(&ctx_inner).await {
                Ok(UpdateCheckResult::UpToDate { .. }) => {
                    check_note.set(Some("Aplikasi sudah versi terbaru.".to_string()));
                }
                Ok(UpdateCheckResult::UpdateAvailable(next)) => {
                    check_note.set(Some(format!(
                        "Manifest diperbarui: versi v{} tersedia.",
                        next.latest_version
                    )));
                }
                Err(err) => {
                    check_note.set(Some(err));
                }
            }
            checking.set(false);
        });
    };

    let manual_url = info
        .artifact
        .as_ref()
        .map(|a| a.url.clone())
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| info.release_url.clone());

    let manual_open = move |_| {
        if manual_url.trim().is_empty() {
            check_note.set(Some("Tautan rilis manual belum tersedia.".to_string()));
            return;
        }
        if let Err(err) = open_url(&manual_url) {
            check_note.set(Some(err));
        }
    };

    let is_busy = matches!(
        phase(),
        InstallPhase::Downloading { .. }
            | InstallPhase::Installing
            | InstallPhase::Relaunching
    );

    let primary_label = match phase() {
        InstallPhase::Downloading { .. } => "Mengunduh Pembaruan…",
        InstallPhase::Installing => "Menyiapkan Pemasangan…",
        InstallPhase::Relaunching => "Memulai Ulang Aplikasi…",
        InstallPhase::ReadyToInstall { .. } => "Pasang Sekarang",
        InstallPhase::OpenedExternal(_) => "Unduh / Buka Ulang",
        InstallPhase::Idle | InstallPhase::Error(_) => "Perbarui Sekarang",
    };

    let notes_text = if info.notes.trim().is_empty() {
        "Pembaruan stabilitas, keamanan, dan peningkatan performa aplikasi SITUBA.".to_string()
    } else {
        info.notes.trim().to_string()
    };

    rsx! {
        div {
            class: "update-modal-backdrop",
            role: "dialog",
            "aria-modal": "true",
            "aria-labelledby": "mandatory-update-title",
            div { class: "glass-card update-modal-card",
                div { class: "update-modal-head",
                    div { class: "update-modal-brand",
                        img { class: "update-modal-logo", src: "{situba_logo_src()}", alt: "Logo SITUBA" }
                        div {
                            div { class: "update-modal-kicker", "PEMBARUAN WAJIB" }
                            h2 { id: "mandatory-update-title", class: "update-modal-title",
                                "Versi Baru Tersedia"
                            }
                        }
                    }
                    span {
                        class: if info.channel == situba_core::UpdateChannel::Beta {
                            "badge badge-warn"
                        } else {
                            "badge badge-ok"
                        },
                        "{info.channel.label()}"
                    }
                }

                div { class: "update-ver-row",
                    span { class: "update-ver-pill is-old", "v{info.current_version}" }
                    span { class: "update-ver-arrow", UiIcon { icon: Icon::ArrowRight, size: 16 } }
                    span { class: "update-ver-pill is-new", "v{info.latest_version}" }
                    span { class: "update-platform-tag", "{platform_label(&info.platform_key)}" }
                }

                p { class: "update-modal-desc",
                    "Untuk menjaga kompatibilitas data dan keamanan layanan, aplikasi harus diperbarui ke versi terbaru sebelum dapat digunakan kembali."
                }

                div { class: "update-notes-box",
                    div { class: "update-notes-title", "Catatan Rilis" }
                    pre { class: "update-notes-body", "{notes_text}" }
                }

                match phase() {
                    InstallPhase::Downloading { downloaded, total } => {
                        let pct = total
                            .filter(|&t| t > 0)
                            .map(|t| (downloaded.saturating_mul(100) / t).min(100) as u8)
                            .unwrap_or(0);
                        let size_text = match total {
                            Some(t) if t > 0 => format!("{} / {}", fmt_bytes(downloaded), fmt_bytes(t)),
                            _ => fmt_bytes(downloaded),
                        };
                        rsx! {
                            div { class: "update-progress-wrap",
                                div { class: "update-progress-meta",
                                    span { "Mengunduh & memverifikasi SHA-256…" }
                                    span { "{pct}% ({size_text})" }
                                }
                                div { class: "update-progress-track",
                                    div { class: "update-progress-fill", style: "width: {pct}%;" }
                                }
                            }
                        }
                    }
                    InstallPhase::Installing | InstallPhase::Relaunching => rsx! {
                        div { class: "alert alert-info", style: "margin-bottom:14px;",
                            div { class: "spinner", style: "width:16px;height:16px;border-width:2px;margin:0;" }
                            span { "{primary_label}" }
                        }
                    },
                    InstallPhase::ReadyToInstall { ref message, .. } => rsx! {
                        div { class: "alert alert-info", style: "margin-bottom:14px;",
                            UiIcon { icon: Icon::Info, size: 18 }
                            span { "{message}" }
                        }
                    },
                    InstallPhase::OpenedExternal(ref path) => rsx! {
                        div { class: "alert alert-info", style: "margin-bottom:14px;",
                            UiIcon { icon: Icon::Info, size: 18 }
                            span { "Berkas rilis dibuka di Finder ({path}). Ekstrak dan pindahkan SITUBA.app ke Applications lalu buka ulang aplikasi." }
                        }
                    },
                    InstallPhase::Error(ref err) => rsx! {
                        div { class: "alert alert-error", style: "margin-bottom:14px;",
                            UiIcon { icon: Icon::Alert, size: 18 }
                            span { "{err}" }
                        }
                    },
                    InstallPhase::Idle => rsx! {},
                }

                if let Some(note) = check_note() {
                    div { class: "alert alert-warn", style: "margin-bottom:14px;",
                        UiIcon { icon: Icon::Info, size: 16 }
                        span { "{note}" }
                    }
                }

                div { class: "update-modal-actions",
                    button {
                        class: "glass-button-cta",
                        r#type: "button",
                        disabled: is_busy,
                        onclick: start_update,
                        UiIcon { icon: Icon::Download, size: 17 }
                        span { "{primary_label}" }
                    }
                    button {
                        class: "btn btn-secondary",
                        r#type: "button",
                        disabled: is_busy || checking(),
                        onclick: recheck,
                        UiIcon { icon: Icon::Refresh, size: 16 }
                        span { if checking() { "Memeriksa…" } else { "Cek Ulang" } }
                    }
                }

                div { class: "update-fallback-wrap",
                    button {
                        class: "update-fallback-link",
                        r#type: "button",
                        onclick: manual_open,
                        UiIcon { icon: Icon::ExternalLink, size: 13 }
                        span { "Unduh manual lewat browser" }
                    }
                }
            }
        }
    }
}

fn fmt_bytes(bytes: u64) -> String {
    const MB: f64 = 1_048_576.0;
    const KB: f64 = 1_024.0;
    if bytes >= 1_048_576 {
        format!("{:.1} MB", (bytes as f64) / MB)
    } else if bytes >= 1_024 {
        format!("{:.0} KB", (bytes as f64) / KB)
    } else {
        format!("{bytes} B")
    }
}
