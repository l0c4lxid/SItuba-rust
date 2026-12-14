//! Release manifest checking, channel routing, SemVer comparison, and SHA-256 verified downloads.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

pub const DEFAULT_GITHUB_REPO: &str = "l0c4lxid/SItuba-rust";
pub const CHANNEL_BETA_TAG: &str = "channel-beta";

fn default_mandatory() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Beta,
}

impl UpdateChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            UpdateChannel::Stable => "stable",
            UpdateChannel::Beta => "beta",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            UpdateChannel::Stable => "Stable",
            UpdateChannel::Beta => "Beta",
        }
    }

    pub fn parse_str(raw: &str) -> Self {
        if raw.trim().eq_ignore_ascii_case("beta") {
            UpdateChannel::Beta
        } else {
            UpdateChannel::Stable
        }
    }

    pub fn manifest_url(self, repo: &str) -> String {
        let clean_repo = repo.trim().trim_matches('/');
        match self {
            UpdateChannel::Stable => {
                format!("https://github.com/{clean_repo}/releases/latest/download/manifest.json")
            }
            UpdateChannel::Beta => {
                format!(
                    "https://github.com/{clean_repo}/releases/download/{CHANNEL_BETA_TAG}/manifest.json"
                )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateArtifact {
    pub filename: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub version: String,
    pub channel: String,
    pub published_at: Option<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default = "default_mandatory")]
    pub mandatory: bool,
    #[serde(default)]
    pub release_url: String,
    #[serde(default)]
    pub artifacts: BTreeMap<String, UpdateArtifact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub channel: UpdateChannel,
    pub notes: String,
    pub published_at: Option<String>,
    pub mandatory: bool,
    pub release_url: String,
    pub platform_key: String,
    pub artifact: Option<UpdateArtifact>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckResult {
    UpToDate {
        current_version: String,
        channel: UpdateChannel,
    },
    UpdateAvailable(UpdateInfo),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: Option<u64>,
}

impl DownloadProgress {
    pub fn percent(self) -> Option<u8> {
        let total = self.total?;
        if total == 0 {
            return None;
        }
        let pct = self.downloaded.saturating_mul(100) / total;
        Some(pct.min(100) as u8)
    }
}

pub fn current_platform_key() -> &'static str {
    #[cfg(all(target_os = "android", target_arch = "aarch64"))]
    {
        "android-arm64"
    }
    #[cfg(all(target_os = "android", target_arch = "x86_64"))]
    {
        "android-x86_64"
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        "windows-x86_64"
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        "linux-x86_64"
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        "macos-aarch64"
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        "macos-x86_64"
    }
    #[cfg(not(any(
        all(target_os = "android", target_arch = "aarch64"),
        all(target_os = "android", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
    )))]
    {
        "unknown"
    }
}

pub fn platform_label(key: &str) -> &'static str {
    match key {
        "android-arm64" => "Android (ARM64)",
        "android-x86_64" => "Android (x86_64)",
        "windows-x86_64" => "Windows (64-bit)",
        "linux-x86_64" => "Linux (x86_64)",
        "macos-aarch64" => "macOS (Apple Silicon)",
        "macos-x86_64" => "macOS (Intel)",
        _ => "Platform Tidak Dikenal",
    }
}

pub fn normalize_version(raw: &str) -> &str {
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed)
}

pub fn is_newer_version(current: &str, candidate: &str) -> std::result::Result<bool, String> {
    let cur_norm = normalize_version(current);
    let cand_norm = normalize_version(candidate);
    let cur = semver::Version::parse(cur_norm)
        .map_err(|e| format!("Versi aplikasi saat ini tidak valid ({cur_norm}): {e}"))?;
    let cand = semver::Version::parse(cand_norm)
        .map_err(|e| format!("Versi rilis tidak valid ({cand_norm}): {e}"))?;
    Ok(cand > cur)
}

pub fn compute_android_version_code(version_str: &str) -> std::result::Result<u32, String> {
    let norm = normalize_version(version_str);
    let ver = semver::Version::parse(norm)
        .map_err(|e| format!("Versi Android tidak valid ({norm}): {e}"))?;

    let major = u32::try_from(ver.major).map_err(|_| "Major version terlalu besar.".to_string())?;
    let minor = u32::try_from(ver.minor).map_err(|_| "Minor version terlalu besar.".to_string())?;
    let patch = u32::try_from(ver.patch).map_err(|_| "Patch version terlalu besar.".to_string())?;

    let offset: u32 = if ver.pre.is_empty() {
        99
    } else {
        ver.pre
            .as_str()
            .rsplit('.')
            .find_map(|part| part.parse::<u32>().ok())
            .map(|n| n.clamp(1, 98))
            .unwrap_or(1)
    };

    major
        .checked_mul(1_000_000)
        .and_then(|v| v.checked_add(minor.saturating_mul(10_000)))
        .and_then(|v| v.checked_add(patch.saturating_mul(100)))
        .and_then(|v| v.checked_add(offset))
        .ok_or_else(|| "Perhitungan versionCode Android melebihi batas u32.".to_string())
}

pub fn evaluate_manifest(
    current_version: &str,
    channel: UpdateChannel,
    platform_key: &str,
    manifest: UpdateManifest,
) -> std::result::Result<UpdateCheckResult, String> {
    let current_clean = normalize_version(current_version).to_string();
    let latest_clean = normalize_version(&manifest.version).to_string();

    if !is_newer_version(&current_clean, &latest_clean)? {
        return Ok(UpdateCheckResult::UpToDate {
            current_version: current_clean,
            channel,
        });
    }

    let artifact = manifest.artifacts.get(platform_key).cloned();
    Ok(UpdateCheckResult::UpdateAvailable(UpdateInfo {
        current_version: current_clean,
        latest_version: latest_clean,
        channel,
        notes: manifest.notes,
        published_at: manifest.published_at,
        mandatory: manifest.mandatory,
        release_url: manifest.release_url,
        platform_key: platform_key.to_string(),
        artifact,
    }))
}

pub fn verify_sha256_bytes(bytes: &[u8], expected_hex: &str) -> std::result::Result<(), String> {
    let expected = expected_hex.trim();
    if expected.is_empty() {
        return Err("Checksum SHA-256 pada manifest kosong.".to_string());
    }
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let actual = format_sha256_hex(&hasher.finalize());
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(format!(
            "Verifikasi SHA-256 gagal (diharapkan {expected}, diterima {actual})."
        ));
    }
    Ok(())
}

pub fn validate_download_url(url: &str) -> std::result::Result<(), String> {
    let trimmed = url.trim();
    let rest = trimmed
        .strip_prefix("https://")
        .ok_or_else(|| "URL unduhan pembaruan harus menggunakan HTTPS.".to_string())?;
    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() || host.contains(char::is_whitespace) {
        return Err("Host URL unduhan pembaruan tidak valid.".to_string());
    }
    Ok(())
}

fn format_sha256_hex(digest: &[u8]) -> String {
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn build_http_client() -> crate::Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent("SITUBA-Updater")
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(crate::Error::from)
}

async fn fetch_manifest_url(
    client: &reqwest::Client,
    url: &str,
) -> crate::Result<Option<UpdateManifest>> {
    let resp = client.get(url).send().await?;
    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(crate::Error::Api(format!(
            "Gagal memeriksa pembaruan (HTTP {}).",
            status.as_u16()
        )));
    }
    let manifest = resp.json::<UpdateManifest>().await?;
    Ok(Some(manifest))
}

pub async fn fetch_manifest(
    repo: &str,
    channel: UpdateChannel,
) -> crate::Result<Option<UpdateManifest>> {
    let client = build_http_client()?;
    let primary_url = channel.manifest_url(repo);
    match fetch_manifest_url(&client, &primary_url).await? {
        Some(manifest) => Ok(Some(manifest)),
        None if channel == UpdateChannel::Beta => {
            let fallback_url = UpdateChannel::Stable.manifest_url(repo);
            fetch_manifest_url(&client, &fallback_url).await
        }
        None => Ok(None),
    }
}

pub async fn check_for_update(
    repo: &str,
    current_version: &str,
    channel: UpdateChannel,
    platform_key: &str,
) -> crate::Result<UpdateCheckResult> {
    let current_clean = normalize_version(current_version).to_string();
    let Some(manifest) = fetch_manifest(repo, channel).await? else {
        return Ok(UpdateCheckResult::UpToDate {
            current_version: current_clean,
            channel,
        });
    };

    evaluate_manifest(&current_clean, channel, platform_key, manifest)
        .map_err(crate::Error::Api)
}

pub async fn download_artifact_verified<F>(
    artifact: &UpdateArtifact,
    dest_path: &Path,
    mut on_progress: F,
) -> std::result::Result<(), String>
where
    F: FnMut(DownloadProgress),
{
    validate_download_url(&artifact.url)?;
    let expected_sha = artifact.sha256.trim();
    if expected_sha.is_empty() {
        return Err("Checksum SHA-256 pada manifest kosong.".to_string());
    }

    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Gagal membuat folder unduhan pembaruan: {e}"))?;
    }

    let part_path = Path::new(&format!("{}.part", dest_path.display())).to_path_buf();
    let _ = std::fs::remove_file(&part_path);

    let client = reqwest::Client::builder()
        .user_agent("SITUBA-Updater")
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| format!("Gagal membuat HTTP client unduhan: {e}"))?;

    let mut resp = client
        .get(&artifact.url)
        .send()
        .await
        .map_err(|e| format!("Gagal mengunduh pembaruan: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Server mengembalikan HTTP {} saat mengunduh pembaruan.",
            resp.status().as_u16()
        ));
    }

    let total = resp.content_length().or((artifact.size > 0).then_some(artifact.size));
    on_progress(DownloadProgress {
        downloaded: 0,
        total,
    });

    let mut file = std::fs::File::create(&part_path)
        .map_err(|e| format!("Gagal membuat berkas sementara pembaruan: {e}"))?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;

    let stream_res: std::result::Result<(), String> = async {
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| format!("Koneksi terputus saat mengunduh pembaruan: {e}"))?
        {
            file.write_all(&chunk)
                .map_err(|e| format!("Gagal menulis berkas pembaruan: {e}"))?;
            hasher.update(&chunk);
            downloaded = downloaded.saturating_add(chunk.len() as u64);
            on_progress(DownloadProgress { downloaded, total });
        }
        file.flush()
            .map_err(|e| format!("Gagal menyelesaikan penulisan berkas pembaruan: {e}"))?;
        Ok(())
    }
    .await;

    drop(file);

    if let Err(err) = stream_res {
        let _ = std::fs::remove_file(&part_path);
        return Err(err);
    }

    let actual_sha = format_sha256_hex(&hasher.finalize());
    if !actual_sha.eq_ignore_ascii_case(expected_sha) {
        let _ = std::fs::remove_file(&part_path);
        return Err(format!(
            "File unduhan rusak atau tidak cocok checksum SHA-256 (diharapkan {expected_sha}, diterima {actual_sha})."
        ));
    }

    if dest_path.exists() {
        let _ = std::fs::remove_file(dest_path);
    }
    std::fs::rename(&part_path, dest_path).map_err(|e| {
        let _ = std::fs::remove_file(&part_path);
        format!("Gagal memindahkan berkas pembaruan: {e}")
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest(version: &str) -> UpdateManifest {
        let mut artifacts = BTreeMap::new();
        artifacts.insert(
            "android-arm64".to_string(),
            UpdateArtifact {
                filename: format!("situba-v{version}-android-arm64-v8a.apk"),
                url: format!("https://github.com/l0c4lxid/SItuba-rust/releases/download/v{version}/situba-v{version}-android-arm64-v8a.apk"),
                sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
                size: 1024,
            },
        );
        UpdateManifest {
            version: version.to_string(),
            channel: "stable".to_string(),
            published_at: Some("2026-12-14T10:00:00Z".to_string()),
            notes: "- Perbaikan stabilitas".to_string(),
            mandatory: true,
            release_url: format!("https://github.com/l0c4lxid/SItuba-rust/releases/tag/v{version}"),
            artifacts,
        }
    }

    #[test]
    fn semver_comparison_handles_stable_beta_and_downgrade() {
        assert!(is_newer_version("0.1.0", "0.2.0").unwrap());
        assert!(is_newer_version("v0.1.0", "v0.2.0").unwrap());
        assert!(!is_newer_version("v0.1.0", "0.1.0").unwrap());
        assert!(!is_newer_version("0.2.0", "0.1.9").unwrap());

        assert!(is_newer_version("0.2.0-beta.1", "0.2.0-beta.2").unwrap());
        assert!(is_newer_version("0.2.0-beta.2", "0.2.0-beta.10").unwrap());
        assert!(is_newer_version("0.2.0-beta.10", "0.2.0").unwrap());
        assert!(!is_newer_version("0.2.0", "0.2.0-beta.1").unwrap());

        assert!(is_newer_version("not-a-ver", "0.2.0").is_err());
        assert!(is_newer_version("0.1.0", "bad").is_err());
    }

    #[test]
    fn android_version_code_is_monotonic_across_prerelease_and_stable() {
        let b1 = compute_android_version_code("0.2.0-beta.1").unwrap();
        let b2 = compute_android_version_code("0.2.0-beta.2").unwrap();
        let b10 = compute_android_version_code("0.2.0-beta.10").unwrap();
        let stable = compute_android_version_code("0.2.0").unwrap();
        let next_beta = compute_android_version_code("0.2.1-beta.1").unwrap();

        assert_eq!(b1, 20_001);
        assert_eq!(stable, 20_099);
        assert!(b1 < b2);
        assert!(b2 < b10);
        assert!(b10 < stable);
        assert!(stable < next_beta);
    }

    #[test]
    fn channel_urls_and_parsing_work() {
        assert_eq!(UpdateChannel::parse_str("BETA"), UpdateChannel::Beta);
        assert_eq!(UpdateChannel::parse_str("stable"), UpdateChannel::Stable);
        assert_eq!(UpdateChannel::parse_str("other"), UpdateChannel::Stable);

        assert_eq!(
            UpdateChannel::Stable.manifest_url("l0c4lxid/SItuba-rust"),
            "https://github.com/l0c4lxid/SItuba-rust/releases/latest/download/manifest.json"
        );
        assert_eq!(
            UpdateChannel::Beta.manifest_url("l0c4lxid/SItuba-rust"),
            "https://github.com/l0c4lxid/SItuba-rust/releases/download/channel-beta/manifest.json"
        );
    }

    #[test]
    fn evaluate_manifest_selects_matching_or_missing_artifact() {
        let res = evaluate_manifest(
            "0.1.0",
            UpdateChannel::Stable,
            "android-arm64",
            sample_manifest("0.2.0"),
        )
        .unwrap();
        match res {
            UpdateCheckResult::UpdateAvailable(info) => {
                assert_eq!(info.latest_version, "0.2.0");
                assert!(info.artifact.is_some());
                assert!(info.mandatory);
            }
            other => panic!("expected UpdateAvailable, got {other:?}"),
        }

        let res_no_art = evaluate_manifest(
            "0.1.0",
            UpdateChannel::Stable,
            "linux-x86_64",
            sample_manifest("0.2.0"),
        )
        .unwrap();
        match res_no_art {
            UpdateCheckResult::UpdateAvailable(info) => {
                assert!(info.artifact.is_none());
            }
            other => panic!("expected UpdateAvailable, got {other:?}"),
        }

        let res_same = evaluate_manifest(
            "0.2.0",
            UpdateChannel::Stable,
            "android-arm64",
            sample_manifest("0.2.0"),
        )
        .unwrap();
        assert_eq!(
            res_same,
            UpdateCheckResult::UpToDate {
                current_version: "0.2.0".to_string(),
                channel: UpdateChannel::Stable
            }
        );
    }

    #[test]
    fn sha256_verification_accepts_case_insensitive_and_rejects_bad_input() {
        let empty_sha = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert!(verify_sha256_bytes(b"", empty_sha).is_ok());
        assert!(verify_sha256_bytes(b"", &empty_sha.to_uppercase()).is_ok());
        assert!(verify_sha256_bytes(b"abc", empty_sha).is_err());
        assert!(verify_sha256_bytes(b"", "").is_err());
    }

    #[test]
    fn download_url_requires_https_and_valid_host() {
        assert!(validate_download_url(
            "https://github.com/l0c4lxid/SItuba-rust/releases/download/v0.2.0/app.apk"
        )
        .is_ok());
        assert!(validate_download_url("http://github.com/app.apk").is_err());
        assert!(validate_download_url("file:///tmp/app.apk").is_err());
        assert!(validate_download_url("").is_err());
        assert!(validate_download_url("https:///nohost").is_err());
    }
}
