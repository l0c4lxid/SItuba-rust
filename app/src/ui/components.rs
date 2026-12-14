use chrono::{DateTime, Datelike, Local, NaiveDate, Utc, Weekday};
use dioxus::prelude::*;
use serde::Deserialize;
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
        crate::android_bridge::save_and_share_xlsx(default_name, bytes)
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
        crate::android_bridge::open_external_url(&clean)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedFile {
    pub name: String,
    pub bytes: Vec<u8>,
    pub mime: String,
}

pub async fn pick_file(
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
        let _ = (title, filter_name);
        pick_file_webview(extensions).await
    }
}

#[derive(Debug, Deserialize)]
struct GpsEvalResult {
    status: String,
    lat: Option<f64>,
    lng: Option<f64>,
    message: Option<String>,
}

/// Requests a single high-accuracy GPS reading from WebView `navigator.geolocation`.
pub async fn request_gps_location() -> Result<(f64, f64), String> {
    let mut eval = dioxus::document::eval(
        r#"
        (function() {
            if (!navigator.geolocation) {
                dioxus.send({ status: "error", message: "Perangkat atau WebView tidak mendukung GPS Geolocation." });
                return;
            }
            navigator.geolocation.getCurrentPosition(
                function(pos) {
                    dioxus.send({
                        status: "ok",
                        lat: pos.coords.latitude,
                        lng: pos.coords.longitude
                    });
                },
                function(err) {
                    var msg = "Gagal mengambil koordinat GPS.";
                    if (err && err.code === 1) {
                        msg = "Izin akses lokasi GPS ditolak. Izinkan akses lokasi di pengaturan aplikasi.";
                    } else if (err && err.code === 2) {
                        msg = "Sinyal lokasi GPS tidak tersedia. Pastikan GPS perangkat aktif.";
                    } else if (err && err.code === 3) {
                        msg = "Waktu permintaan GPS habis. Coba lagi di area terbuka.";
                    }
                    dioxus.send({ status: "error", message: msg });
                },
                { enableHighAccuracy: true, timeout: 15000, maximumAge: 10000 }
            );
        })();
        "#,
    );

    let res: GpsEvalResult = eval
        .recv()
        .await
        .map_err(|e| format!("Gagal berkomunikasi dengan layanan lokasi: {e}"))?;

    if res.status == "ok" {
        match (res.lat, res.lng) {
            (Some(lat), Some(lng)) if lat.is_finite() && lng.is_finite() => Ok((lat, lng)),
            _ => Err("Koordinat GPS tidak valid.".to_string()),
        }
    } else {
        Err(res
            .message
            .unwrap_or_else(|| "Gagal mengambil koordinat GPS.".to_string()))
    }
}

#[cfg(any(target_os = "android", test))]
fn accept_for_extensions(extensions: &[&str]) -> String {
    let lower: Vec<String> = extensions
        .iter()
        .map(|s| s.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if lower.is_empty() {
        return "*/*".to_string();
    }
    let has_pdf = lower.iter().any(|e| e == "pdf");
    let only_images = lower
        .iter()
        .all(|e| matches!(e.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif"));
    if only_images {
        "image/*".to_string()
    } else if has_pdf && lower.iter().any(|e| matches!(e.as_str(), "png" | "jpg" | "jpeg" | "webp")) {
        "application/pdf,image/*".to_string()
    } else if has_pdf && lower.len() == 1 {
        "application/pdf".to_string()
    } else {
        lower
            .iter()
            .map(|e| format!(".{e}"))
            .collect::<Vec<_>>()
            .join(",")
    }
}

#[cfg(target_os = "android")]
#[derive(Debug, Deserialize)]
struct PickEvalResult {
    status: String,
    name: Option<String>,
    mime: Option<String>,
    base64: Option<String>,
    message: Option<String>,
}

#[cfg(target_os = "android")]
async fn pick_file_webview(extensions: &[&str]) -> Result<Option<PickedFile>, String> {
    let accept_json = serde_json::to_string(&accept_for_extensions(extensions))
        .unwrap_or_else(|_| "\"*/*\"".to_string());
    let script = format!(
        r#"
        (function() {{
            var accept = {accept_json};
            var input = document.createElement("input");
            input.type = "file";
            input.accept = accept;
            input.style.position = "fixed";
            input.style.left = "-9999px";
            input.style.top = "-9999px";
            input.style.opacity = "0";
            document.body.appendChild(input);

            var settled = false;
            var picked = false;
            function cleanup() {{
                window.removeEventListener("focus", onFocus);
                if (input.parentNode) {{
                    input.parentNode.removeChild(input);
                }}
            }}
            function finish(payload) {{
                if (settled) return;
                settled = true;
                cleanup();
                dioxus.send(payload);
            }}
            function onFocus() {{
                setTimeout(function() {{
                    if (!picked && !settled && (!input.files || input.files.length === 0)) {{
                        finish({{ status: "cancel" }});
                    }}
                }}, 2500);
            }}

            input.addEventListener("cancel", function() {{
                finish({{ status: "cancel" }});
            }});
            input.addEventListener("change", function() {{
                var file = input.files && input.files[0];
                if (!file) {{
                    finish({{ status: "cancel" }});
                    return;
                }}
                picked = true;
                if (file.size > 52428800) {{
                    finish({{ status: "error", message: "Ukuran berkas maksimal 50 MB." }});
                    return;
                }}
                try {{
                    var reader = new FileReader();
                    reader.onload = function() {{
                        var dataUrl = typeof reader.result === "string" ? reader.result : "";
                        var comma = dataUrl.indexOf(",");
                        var b64 = comma >= 0 ? dataUrl.slice(comma + 1) : "";
                        if (!b64) {{
                            finish({{ status: "error", message: "Data berkas kosong atau tidak dapat dibaca." }});
                            return;
                        }}
                        finish({{
                            status: "ok",
                            name: file.name || "file",
                            mime: file.type || "",
                            base64: b64
                        }});
                    }};
                    reader.onerror = function() {{
                        finish({{ status: "error", message: "Gagal membaca berkas yang dipilih." }});
                    }};
                    reader.readAsDataURL(file);
                }} catch (e) {{
                    finish({{ status: "error", message: "Gagal membaca berkas yang dipilih." }});
                }}
            }});

            window.addEventListener("focus", onFocus);
            input.click();
        }})();
        "#
    );

    let mut eval = dioxus::document::eval(&script);
    let res: PickEvalResult = eval
        .recv()
        .await
        .map_err(|e| format!("Gagal membuka pemilih berkas Android: {e}"))?;

    match res.status.as_str() {
        "cancel" => Ok(None),
        "ok" => {
            let name = res
                .name
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "file".to_string());
            let b64 = res
                .base64
                .ok_or_else(|| "Data berkas kosong.".to_string())?;
            let bytes = decode_base64(&b64)?;
            let mime = res
                .mime
                .map(|m| m.trim().to_string())
                .filter(|m| !m.is_empty())
                .unwrap_or_else(|| guess_mime(&name).to_string());
            Ok(Some(PickedFile { name, bytes, mime }))
        }
        _ => Err(res
            .message
            .unwrap_or_else(|| "Gagal memilih berkas.".to_string())),
    }
}

#[cfg(any(target_os = "android", test))]
fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }

    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if cleaned.is_empty() {
        return Ok(Vec::new());
    }
    if cleaned.len() % 4 != 0 {
        return Err("Data berkas base64 tidak valid.".to_string());
    }

    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    for (idx, chunk) in cleaned.chunks_exact(4).enumerate() {
        let is_last = (idx + 1) * 4 == cleaned.len();
        let a = val(chunk[0]).ok_or_else(|| "Karakter base64 tidak valid.".to_string())?;
        let b = val(chunk[1]).ok_or_else(|| "Karakter base64 tidak valid.".to_string())?;
        let c_pad = chunk[2] == b'=';
        let d_pad = chunk[3] == b'=';
        if (c_pad && !d_pad) || ((c_pad || d_pad) && !is_last) {
            return Err("Padding base64 tidak valid.".to_string());
        }
        let c = if c_pad {
            0
        } else {
            val(chunk[2]).ok_or_else(|| "Karakter base64 tidak valid.".to_string())?
        };
        let d = if d_pad {
            0
        } else {
            val(chunk[3]).ok_or_else(|| "Karakter base64 tidak valid.".to_string())?
        };

        out.push((a << 2) | (b >> 4));
        if !c_pad {
            out.push((b << 4) | (c >> 2));
        }
        if !d_pad {
            out.push((c << 6) | d);
        }
    }
    Ok(out)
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

#[cfg(test)]
mod tests {
    use super::{accept_for_extensions, decode_base64};

    #[test]
    fn base64_decodes_padded_and_binary() {
        assert_eq!(decode_base64("").unwrap(), b"");
        assert_eq!(decode_base64("SGVsbG8=").unwrap(), b"Hello");
        assert_eq!(decode_base64("U0lUVUJB").unwrap(), b"SITUBA");
        assert_eq!(decode_base64("/+8=").unwrap(), &[0xFF, 0xEF]);
        assert!(decode_base64("abc").is_err());
        assert!(decode_base64("SG=s").is_err());
    }

    #[test]
    fn accept_maps_image_and_pdf_filters() {
        assert_eq!(
            accept_for_extensions(&["png", "jpg", "jpeg", "webp"]),
            "image/*"
        );
        assert_eq!(
            accept_for_extensions(&["pdf", "png", "jpg"]),
            "application/pdf,image/*"
        );
        assert_eq!(accept_for_extensions(&["pdf"]), "application/pdf");
    }
}
