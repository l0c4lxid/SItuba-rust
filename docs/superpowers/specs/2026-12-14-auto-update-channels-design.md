# Design Spec: Multi-Platform GitHub Actions Release Pipeline, Update Channels & Mandatory In-App Auto-Updater

**Date:** 2026-12-14
**Repository:** `l0c4lxid/SItuba-rust` (public GitHub repository)
**Status:** Approved

---

## 1. Intent & Context

SITUBA Rust (`situba-core` + `situba` Dioxus 0.7 desktop/Android app) needs an automated multi-platform release pipeline and an enforced in-app update mechanism so field workers (Kader, Kelurahan, Puskesmas, Pemda) always run the latest supported version across Android APKs and desktop builds (`Windows`, `Linux`, `macOS`).

## 2. Goals, Non-Goals & Anti-Goals

### Goals
- Automated multi-platform builds via GitHub Actions on SemVer tag pushes (`vX.Y.Z` for `stable`, `vX.Y.Z-beta.N` for `beta`):
  - Android signed release APKs (`arm64-v8a`, `x86_64`)
  - Windows (`x86_64`)
  - Linux (`x86_64`)
  - macOS (`aarch64`, `x86_64`)
- User-selectable update channels (`stable` default, `beta` opt-in) persisted locally across sessions.
- Automatic update check on startup and every 30 minutes, plus manual check and channel switch in Profile.
- Strictly blocking mandatory update popup (`MandatoryUpdateModal`) whenever a newer version is detected, with streaming in-app download, progress indicator, SHA-256 verification, and platform-native installation/self-replacement.

### Non-Goals
- No changes to the Supabase PostgreSQL schema or RLS policies.
- No silent background installs bypassing Android OS PackageInstaller confirmation or macOS bundle replacement rules.

### Anti-Goals
- Never block offline devices that have not cached a pending update (while keeping previously detected pending updates locked even if the user turns off connectivity).
- Never hit GitHub REST API rate limits (`api.github.com` 60 req/hour/IP) when many Puskesmas/Kader devices share one IP.
- Never allow version mismatch loops caused by release tags diverging from `Cargo.toml` `[workspace.package].version`.

## 3. Approaches Considered

1. **GitHub Releases + In-App Download & Auto-Install (Chosen):**
   Static `manifest.json` hosted directly on GitHub Releases (`releases/latest/download/manifest.json` for `stable` and `releases/download/channel-beta/manifest.json` for `beta`). Streaming download with SHA-256 verification and native Android `FileProvider` APK installer / desktop binary self-replace, plus a fallback "Unduh manual lewat browser" link. Zero infrastructure cost, no DB migrations, no API rate limit, and smoothest UX for non-technical users.
2. **GitHub Releases + Browser Direct Download:**
   Simpler Android permissions, but forces field users to find and open APKs manually from the browser Downloads folder.
3. **Supabase-Backed Release Control Table:**
   Adds remote rollback toggles, but requires a new SQL migration (`0005_...`) and storing Supabase secrets in GitHub Actions.

## 4. Technical Design Summary

### Rate-Limit-Free Manifest & Rolling Beta Tag
- `stable` channel reads: `https://github.com/<repo>/releases/latest/download/manifest.json`
- `beta` channel reads: `https://github.com/<repo>/releases/download/channel-beta/manifest.json` (with fallback to `stable` on HTTP 404).
- HTTP `404` on manifest fetch (before any release exists) is treated as up-to-date.
- `manifest.json` contains `version`, `channel`, `published_at`, `notes`, `mandatory: true`, `release_url`, and `artifacts` keyed by `android-arm64`, `android-x86_64`, `windows-x86_64`, `linux-x86_64`, `macos-aarch64`, `macos-x86_64` (`filename`, `url`, `sha256`, `size`).

### Core & App Updater Modules
- `situba-core::updater`: SemVer 2.0 comparison (`semver`), monotonic Android `versionCode` calculation (`major * 1_000_000 + minor * 10_000 + patch * 100 + offset` where stable = `99`, beta `N` = `1..=98`), manifest fetching/evaluation, HTTPS URL validation, and streaming SHA-256 verified artifact download.
- `app/src/updater.rs`: Channel & pending update persistence (`SharedPreferences` on Android, local config dir on desktop), `updates/` directory management, stale `.old` cleanup on boot, and `apply_downloaded_update`:
  - Android: `PackageManager.canRequestPackageInstalls()` check + `MANAGE_UNKNOWN_APP_SOURCES` prompt if needed + `FileProvider` (`id.go.situba.app.fileprovider`) `ACTION_VIEW` APK installer.
  - Windows: rename running `.exe` to `.exe.old`, copy new `.exe` (with rollback on failure), spawn new `.exe`, exit old process.
  - Linux: `chmod 0755`, sibling `.new` atomic `rename`, spawn & exit.
  - macOS: open downloaded `.zip` via `open::that`.
- `app/src/ui/update_modal.rs`: Blocking Glassmorphism modal rendered in `Root` above both auth screens and `Shell`, with no close/skip controls.
- `app/src/ui/profile.rs`: Adds "Pembaruan & Channel Aplikasi" card for viewing version/platform, switching `Stable`/`Beta`, and manually checking updates.

### GitHub Actions Pipeline
- `.github/workflows/release.yml` + `.github/scripts/generate_manifest.py` + `scripts/build-android.sh` (synced with `scripts/build-android.ps1`).
- Verifies tag version equals `Cargo.toml` version, builds all 6 targets, signs Android APKs using GitHub Secrets (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`), generates `manifest.json` & `SHA256SUMS.txt`, publishes release `v<ver>`, and updates rolling tag `channel-beta`.
