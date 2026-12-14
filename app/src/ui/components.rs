use dioxus::prelude::*;

use chrono::{DateTime, Datelike, Local, NaiveDate, Utc, Weekday};
use situba_core::client::normalize_external_url;

use crate::ui::icons::{Icon, UiIcon};

#[component]
pub fn Loading() -> Element {
    rsx! {
        div { class: "glass-card empty",
            div { class: "spinner" }
            p { "Memuat data…" }
        }
    }
}

#[component]
pub fn ErrorBox(message: String) -> Element {
    rsx! {
        div { class: "alert alert-error",
            UiIcon { icon: Icon::Alert, size: 18 }
            span { "{message}" }
        }
    }
}

#[component]
pub fn StatusBadge(suspect: bool) -> Element {
    if suspect {
        rsx! {
            span { class: "badge badge-danger",
                UiIcon { icon: Icon::Alert, size: 13 }
                "Suspek TBC"
            }
        }
    } else {
        rsx! {
            span { class: "badge badge-ok",
                UiIcon { icon: Icon::CheckDouble, size: 13 }
                "Non Suspek"
            }
        }
    }
}

const MONTHS_SHORT_ID: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];
const MONTHS_FULL_ID: [&str; 12] = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni",
    "Juli", "Agustus", "September", "Oktober", "November", "Desember",
];

fn weekday_id(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "Senin",
        Weekday::Tue => "Selasa",
        Weekday::Wed => "Rabu",
        Weekday::Thu => "Kamis",
        Weekday::Fri => "Jumat",
        Weekday::Sat => "Sabtu",
        Weekday::Sun => "Minggu",
    }
}

pub fn fmt_date_id(value: Option<NaiveDate>) -> String {
    value
        .map(|d| {
            let month = MONTHS_FULL_ID
                .get((d.month().saturating_sub(1)) as usize)
                .copied()
                .unwrap_or("");
            format!("{:02} {month} {}", d.day(), d.year())
        })
        .unwrap_or_else(|| "-".into())
}

pub fn fmt_date_short_id(value: Option<DateTime<Utc>>) -> String {
    value
        .map(|dt| {
            let local = dt.with_timezone(&Local);
            let month = MONTHS_SHORT_ID
                .get((local.month().saturating_sub(1)) as usize)
                .copied()
                .unwrap_or("");
            format!("{:02} {month} {}", local.day(), local.year())
        })
        .unwrap_or_else(|| "-".into())
}

pub fn fmt_time_wib(value: Option<DateTime<Utc>>) -> String {
    value
        .map(|dt| format!("{} WIB", dt.with_timezone(&Local).format("%H:%M")))
        .unwrap_or_else(|| "-".into())
}

pub fn fmt_datetime_id(value: Option<DateTime<Utc>>) -> String {
    value
        .map(|dt| {
            let local = dt.with_timezone(&Local);
            let month = MONTHS_SHORT_ID
                .get((local.month().saturating_sub(1)) as usize)
                .copied()
                .unwrap_or("");
            format!(
                "{:02} {month} {} {}",
                local.day(),
                local.year(),
                local.format("%H:%M")
            )
        })
        .unwrap_or_else(|| "-".into())
}

pub fn today_chip_id() -> String {
    let local = Local::now();
    let month = MONTHS_SHORT_ID
        .get((local.month().saturating_sub(1)) as usize)
        .copied()
        .unwrap_or("");
    format!(
        "{}, {:02} {month} {}",
        weekday_id(local.weekday()),
        local.day(),
        local.year()
    )
}

pub fn initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace().take(2) {
        if let Some(first) = word.chars().next() {
            out.extend(first.to_uppercase());
        }
    }
    if out.is_empty() {
        "?".into()
    } else {
        out
    }
}

pub fn text_or_dash(value: Option<&str>) -> String {
    match value.map(str::trim) {
        Some(v) if !v.is_empty() => v.to_string(),
        _ => "-".into(),
    }
}

pub fn number_or_dash(value: Option<f64>) -> String {
    match value {
        Some(v) => {
            if (v.fract()).abs() < f64::EPSILON {
                format!("{v:.0}")
            } else {
                format!("{v:.1}")
            }
        }
        None => "-".into(),
    }
}

pub fn save_export(default_name: &str, bytes: &[u8]) -> Result<String, String> {
    #[cfg(not(target_os = "android"))]
    {
        let path = rfd::FileDialog::new()
            .set_title("Simpan ekspor skrining")
            .set_file_name(default_name)
            .add_filter("Excel Workbook", &["xlsx"])
            .save_file()
            .ok_or_else(|| "Penyimpanan dibatalkan.".to_string())?;
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        Ok(path.display().to_string())
    }
    #[cfg(target_os = "android")]
    {
        let dir = crate::config::app_data_dir().unwrap_or_else(std::env::temp_dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(default_name);
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        Ok(path.display().to_string())
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    let clean = normalize_external_url(url)?;
    #[cfg(not(target_os = "android"))]
    {
        open::that(&clean).map_err(|e| format!("Gagal membuka tautan di browser: {e}"))
    }
    #[cfg(target_os = "android")]
    {
        let _ = clean;
        Err("Membuka tautan eksternal belum didukung di Android.".to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedFile {
    pub name: String,
    pub bytes: Vec<u8>,
    pub mime: String,
}

pub fn pick_file(
    title: &str,
    filter_name: &str,
    extensions: &[&str],
) -> Result<Option<PickedFile>, String> {
    #[cfg(not(target_os = "android"))]
    {
        let Some(path) = rfd::FileDialog::new()
            .set_title(title)
            .add_filter(filter_name, extensions)
            .pick_file()
        else {
            return Ok(None);
        };
        let bytes = std::fs::read(&path).map_err(|e| format!("Gagal membaca berkas: {e}"))?;
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file")
            .to_string();
        let mime = guess_mime(&name).to_string();
        Ok(Some(PickedFile { name, bytes, mime }))
    }
    #[cfg(target_os = "android")]
    {
        let _ = (title, filter_name, extensions);
        Err("Pemilih berkas belum didukung di Android.".into())
    }
}

pub fn guess_mime(filename: &str) -> &'static str {
    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

pub fn sanitize_filename(filename: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in filename.trim().chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.') {
            out.push(ch);
            prev_dash = false;
        } else if ch == '-' || ch.is_whitespace() {
            if !prev_dash && !out.is_empty() {
                out.push('-');
                prev_dash = true;
            }
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() || trimmed == "." {
        "file".to_string()
    } else {
        trimmed
    }
}
