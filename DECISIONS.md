# Decisions

Short ADRs, numbered in order and never renumbered. A changed decision gets a new ADR that
supersedes the old one.

## ADR-001: Dioxus 0.7 as the single UI codebase

Status: accepted (2026-12-02)

Context: the app must ship as a native Windows desktop application and as an Android
application, from one codebase, written in Rust. The current UI is Blade + Tailwind.

Decision: use Dioxus 0.7 (stable) with the `desktop` feature for Windows and the `mobile`
feature for Android. UI is written in RSX with plain CSS embedded from the app binary
(no `dx` asset pipeline required for the Windows build).

Consequences: one crate builds both targets. Component code is Rust, not HTML/JS. The
Dioxus CLI (`dx`) is still needed for signed Android packaging and hot reload, but a plain
`cargo build` produces the Windows app.

## ADR-002: Supabase direct from the client with RLS

Status: accepted (2026-12-02)

Context: the Laravel server is being removed; there is no website and no long-running
server to own. Supabase supplies Auth, Postgres and Storage.

Decision: the Rust client talks to Supabase Auth and PostgREST directly with the anon key.
Every table is protected by Row Level Security; a Kader can only read and write their own
screenings and their own/related profiles. No custom API server, no Edge Functions for v1.

Consequences: all authorization rules live in SQL policies and must be tested in the
database. Privileged operations (creating accounts, resetting passwords) are done by an
administrator with the service role key, outside the app.

## ADR-003: Phone number + password login; no WhatsApp

Status: accepted (2026-12-02)

Context: the Laravel app authenticates with a phone number and password and also has a
WhatsApp OTP/reset integration. The WhatsApp integration is excluded from the rewrite.

Decision: keep phone + password via Supabase Auth `signInWithPassword`. Delete every
`wa_*` table and every WhatsApp route, webhook, job and screen. Local numbers are
normalized to E.164 (`08xx` -> `+628xx`) before the Auth call. There is no self-service
registration in v1; accounts are provisioned by an administrator, and inactive accounts
are rejected after login.

Consequences: no SMS/WhatsApp cost, no OTP provider. Password resets require an
administrator for now. A user who enters a non-Indonesian number must enter `+` form.

## ADR-004: Flatten `users` + `user_details` into `profiles`

Status: accepted (2026-12-02)

Context: `users` holds identity/role and `user_details` holds NIK, address, organization,
supervisor, kelurahan, RW/RT. Every read joins the two.

Decision: one `public.profiles` table keyed by `auth.users.id`, holding identity, role and
detail columns. `supervisor_id` points at the Puskesmas profile; `kelurahan_user_id` points
at the Kelurahan profile. `role` is a Postgres enum `pemda | puskesmas | kelurahan | kader`.

Consequences: simpler queries and RLS. The Laravel soft delete is replaced by `is_active`;
deleted accounts are deactivated, not removed.

## ADR-005: Online-only for v1

Status: accepted (2026-12-02)

Context: offline-first needs a local store, conflict resolution, photo queues and a sync
protocol. The Kader flow is small and the first release must be provable.

Decision: every read and write goes to Supabase. When the network is down the app shows a
clear error and keeps unsaved form state.

Consequences: no local database. Offline support is a later ADR. Do not silently queue
writes.

## ADR-006: Start fresh from seed data

Status: accepted (2026-12-02)

Context: the user asked for a clean rewrite; production data remains in the old app.

Decision: the new schema is created empty and filled by `supabase/seed.sql` with demo
Kelurahan Nusukan, Puskesmas Nusukan, kaders and sample screenings. No data dump is
imported.

Consequences: password hashes from PHP are irrelevant. Demo credentials are documented in
the seed file.

## ADR-007: v1 scope is all Kader modules

Status: accepted (2026-12-02)

Context: the user chose "semua modul kader" as the first milestone.

Decision: v1 covers login, dashboard, screening list/search/paging/create/detail/edit/
delete/export, materials, puskesmas info, kelurahan info and profile. Other roles come
later.

Consequences: Puskesmas/Kelurahan/Pemda dashboards are out of scope, but the schema
already carries their profiles because Kader reads its supervisor and kelurahan.

## ADR-008: Drop the public website

Status: accepted (2026-12-02)

Context: the target is two installed apps, no website.

Decision: do not port landing, blog/news, sitemap, robots, privacy or help pages. The
news tables are not created in Supabase.

Consequences: content marketing and public education pages are gone. In-app education
lives in `materials`.

## ADR-009: Screening status is derived, never stored

Status: accepted (2026-12-02)

Context: the Laravel app stores 15 yes/no answers in a JSON column and computes
"Suspek TBC" wherever it is displayed. The rule is: any `gejala_*` answer equal to `ya`.

Decision: store `answers` as `jsonb` and keep the same keys. Compute the status in Rust
with one shared function in `core::screening`. Never persist a status column.

Consequences: one rule, one implementation, identical list/detail/dashboard/export results.
If the rule changes, old rows are re-evaluated, matching current behavior.

## ADR-010: New Supabase accounts; no PHP password import

Status: accepted (2026-12-02)

Context: Laravel stores bcrypt hashes; Supabase Auth also supports bcrypt, but importing
the user table correctly needs identities, tokens and metadata.

Decision: create demo accounts with the Supabase Admin API (script provided) or the SQL in
`supabase/seed-auth.sql`. Demo password is `password123`. Production accounts are created
later during cutover, not in v1.

Consequences: nobody can sign in with an old Laravel password until accounts are
provisioned. This is acceptable because v1 starts from seed data.

## ADR-011: Runtime configuration for Supabase URL / key

Status: accepted (2026-12-02)

Context: the repository is public-ish and keys must not be committed. The app still needs
a project URL and anon/publishable key at startup.

Decision: resolve configuration in this order: environment variables
`SITUBA_SUPABASE_URL` / `SITUBA_SUPABASE_ANON_KEY`, then `config.json` in the OS config
directory, then `rust/app/src/config.rs` defaults. Ship an empty anon key; the app shows a
setup screen until it is filled. Only the anon (publishable) key is used.

Consequences: no secret in git. The service role key is only used by the seeding script and
never by the app.

## ADR-012: XLSX export generated on the client

Status: accepted (2026-12-02)

Context: Laravel used `maatwebsite/excel` on the server. There is no server now.

Decision: build the workbook in Rust with `rust_xlsxwriter`, using the same columns and
question labels as `ScreeningController::exportExcel`. NIK, phone, RT and RW are written as
text. On Windows a native save dialog chooses the path; on Android the file is written to
the app's documents directory (sharing UI comes with the Android wave).

Consequences: no server round-trip. The export column order is a compatibility contract;
change it only with a new ADR.

## ADR-013: Full 4-role feature parity (Pemda, Puskesmas, Kelurahan, Kader)

Status: accepted (2026-12-14) — supersedes ADR-007

Context: After v1 Kader parity was proven, operational parity across the full SITUBA workflow
required supporting Pemda, Puskesmas, and Kelurahan roles directly in the native app without
falling back to the legacy Laravel admin panel.

Decision: Implement full 4-role support in `0002_roles_and_rls.sql` and
`0004_full_feature_parity.sql` alongside role-specific dashboards, Kemitraan Wilayah
(`partnerships.rs`), Verifikasi Pengguna CRUD + bulk activation (`management.rs`), and Kader
detail + `.xlsx` export (`export_kaders_workbook`).

Consequences: All four SITUBA roles operate end-to-end from the Rust client with authorization
enforced by Supabase RLS and trigger guards.

## ADR-014: Self-registration with inactive default, synthetic email auth, and in-app password change

Status: accepted (2026-12-14) — updates ADR-003

Context: New users (`Kader`, `Puskesmas`, `Kelurahan`) need to self-register using their phone
number and select their active supervising Puskesmas/Kelurahan without administrator manual
provisioning for every signup, and signed-in users need self-service password updates.

Decision: Expose a `Register` screen backed by `public.registration_options()` RPC and Supabase
Auth `POST /auth/v1/signup` using the synthetic email format `{phone_digits}@situba.invalid`
(`mailer_autoconfirm: true`). A Postgres trigger (`handle_new_user_registration`) inserts the
`public.profiles` row with `is_active = false`, and `sign_up()` immediately revokes any
transient session until Pemda/Puskesmas/Kelurahan activates the account. Signed-in users change
their password via `PUT /auth/v1/user`. WhatsApp OTP (`wa_*`) remains excluded.

Consequences: Self-registration works securely without exposing privileged service role keys or
SMS/WhatsApp providers, while keeping unverified users blocked from logging in.

## ADR-015: In-app Berita & Testimoni module with Supabase Storage moderation

Status: accepted (2026-12-14) — partially supersedes ADR-008

Context: While the public marketing website and SEO pages remain out of scope, signed-in SITUBA
users need the in-app Berita & Testimoni sharing and moderation workflow from Laravel (`news_posts`).

Decision: Add `public.news_posts`, `guard_news_post_write()`, and the `news-images` Storage
bucket in `0004_full_feature_parity.sql`, plus `app/src/ui/news.rs` (`NewsList`, `NewsForm`,
`NewsDetail`). Any signed-in user may submit a draft (`pending`); Pemda moderates all posts and
Puskesmas moderates its own posts via `publish_news` / `unpublish_news`. Public landing pages,
`sitemap.xml`, `robots.txt`, and unauthenticated web views remain excluded.

Consequences: Field stories, health announcements, and testimonials work inside the native app
without introducing a public web server.

## ADR-016: Self-contained Glassmorphism Hijau Puskesmas UI embedded in Rust

Status: accepted (2026-12-14)

Context: Desktop and mobile native webviews should not rely on external CDN CSS/JS frameworks or
Laravel Blade relative URLs (`/storage/...`, `/img/...`), which caused broken links and offline
styling glitches.

Decision: Embed the full "Glassmorphism Hijau Puskesmas" design system CSS (`css.rs`), inline
SVG icon library (`icons.rs`), and binary logo (`include_bytes!("../../assets/situba-logo.webp")`)
inside the `situba` crate, and resolve Storage/external URLs strictly via `SupabaseClient`.

Consequences: Zero CDN runtime dependencies, predictable styling offline/online, and no raw
relative `<a href="/...">` paths.

## ADR-017: Android native bridges, WebView Geolocation/file picker, and 64-bit split release APKs

Status: accepted (2026-12-14)

Context: Android builds require app-sandbox paths for config/session persistence, file upload
(`screening-photos`, `avatars`, `news-images`, `materials`), opening external maps/PDF URLs,
saving/sharing `.xlsx` exports cleanly on Android 10+ (scoped storage), GPS capture, and smaller
release binaries suitable for distribution. Additionally, `manganis 0.7.10` in Dioxus 0.7
enforces 64-bit Android targets only.

Decision:
- Implement `app/src/android_bridge.rs` using `jni` + `ndk-context` + `webbrowser` for
  `SharedPreferences` synchronous session/profile persistence (`situba_auth`),
  `Context.getFilesDir()`, `Intent.ACTION_VIEW` fallback, and atomic `MediaStore.Downloads`
  (`is_pending` + `Download/SITUBA` + `ClipData` Share Sheet chooser) with
  `getExternalFilesDir("Download")` fallback.
- Make `state.rs` tolerant of transient `Error::Http` outages and run a 300-second background
  `refresh_session_if_needed` loop (`main.rs`) so Android users stay signed in automatically.
- Make `components::pick_file` async across platforms (`rfd` on desktop; detached WebView
  `<input type="file">` with `FileReader.readAsDataURL` base64 transfer on Android) and add
  `request_gps_location()` via `navigator.geolocation`.
- Configure `app/Dioxus.toml` (`compile_sdk = 35`, `target_sdk = 35`, fine location + camera
  permissions, `[android.raw]` `<queries>`, `assets/icon.png`), `[profile.release]` size flags,
  and mobile `env(safe-area-inset-*)` padding (`css.rs`), building 64-bit split APKs
  (`aarch64-linux-android` and `x86_64-linux-android`).

Consequences: Full feature parity on Android without custom Kotlin plugin forks, release APK size
drops from ~94 MB (debug) to ~9.8 MB (`arm64-v8a`), and 32-bit `armeabi-v7a` stays unsupported
until upstream Dioxus drops the 64-bit-only check in `manganis`.

## ADR-018: Multi-platform GitHub Actions release pipeline, update channels, and mandatory in-app auto-updater

Status: accepted (2026-12-14)

Context: SITUBA is distributed via a public GitHub repository (`l0c4lxid/SItuba-rust`) to field
workers on Android (`arm64-v8a`, `x86_64`) and desktop (`Windows`, `Linux`, `macOS`). Field devices
need a zero-friction, enforced update mechanism with `stable` and `beta` release channels,
without introducing paid update servers, Supabase schema changes, or hitting GitHub REST API
rate limits (`60 req/hr/IP`) when multiple clients share a Puskesmas Wi-Fi network.

Decision:
- Build all targets automatically in `.github/workflows/release.yml` on SemVer tag pushes
  (`vX.Y.Z` for `stable`, `vX.Y.Z-beta.N` for `beta`), enforcing `tag == Cargo.toml` version.
  Android release APKs are signed via GitHub Secrets (`ANDROID_KEYSTORE_BASE64`,
  `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`) in
  `scripts/build-android.sh` / `scripts/build-android.ps1` with monotonic `versionCode` and
  `isMinifyEnabled = false` so `FileProvider` and JNI bridges remain intact.
- Generate `manifest.json` + `SHA256SUMS.txt` via `.github/scripts/generate_manifest.py` and serve
  manifests directly from static GitHub Release download URLs (`releases/latest/download/manifest.json`
  for `stable`, and rolling tag `releases/download/channel-beta/manifest.json` for `beta`, falling
  back to `stable` on 404). HTTP `404` when no release exists is treated as up-to-date.
- Implement `situba_core::updater` (SemVer 2.0 comparison, manifest evaluation, HTTPS URL check,
  streaming SHA-256 download) and `app/src/updater.rs` (channel + pending update persistence in
  `SharedPreferences`/local config, stale `.old` cleanup, startup + 30-minute checks, and native
  installation via Android `FileProvider` + `REQUEST_INSTALL_PACKAGES`, Windows `.exe.old`
  self-replace, Linux atomic rename, and macOS archive launch).
- Render `MandatoryUpdateModal` (`app/src/ui/update_modal.rs`) at `Root` level with no dismiss/skip
  controls whenever a newer release is detected (including cached pending updates across restarts),
  while never blocking offline devices that have not cached an update. Expose channel selection and
  manual check in `app/src/ui/profile.rs`.

Consequences: Users on any platform are automatically prompted and guided through verified updates
before continuing to use outdated builds, CI builds remain reproducible and free on public GitHub
runners, and a persistent release keystore in GitHub Secrets guarantees seamless in-place APK
upgrades across versions.
