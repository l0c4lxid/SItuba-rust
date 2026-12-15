# AGENTS.md — Panduan Cepat & Aturan Kontribusi AI

Dokumen ini disiapkan agar sesi AI / chat baru langsung memahami kondisi terkini proyek **SITUBA Rust**, konvensi teknisnya, serta aturan wajib dokumentasi sebelum mengubah kode.

---

## 1. Aturan Wajib: Update Dokumentasi Setiap Kali Merubah Proyek

**WAJIB:** Setiap perubahan kode, UI, rute, skema SQL, konfigurasi, atau aturan kerja **HARUS** diikuti pembaruan file `.md` yang relevan pada tugas yang sama sebelum dinyatakan selesai.

| Jenis Perubahan | File `.md` yang Wajib Diperbarui |
| --- | --- |
| Fitur baru, perubahan UI/alur pengguna, atau cara build/run | `README.md`, `MAP.md`, `AGENTS.md` |
| Tambah/ubah modul Rust, screen/rute `Screen`, atau tabel status Wave | `MAP.md`, `AGENTS.md` |
| Keputusan arsitektur baru atau mengganti keputusan lama (ADR) | `DECISIONS.md` (jangan renumber ADR lama), `MAP.md` |
| Istilah domain baru, struct/enum inti, atau fungsi ekspor/rule | `GLOSSARY.md` |
| Migrasi SQL, RPC, trigger, kebijakan RLS, atau bucket Storage | `supabase/README.md`, `MAP.md`, `AGENTS.md` |
| Konvensi coding, larangan teknis, atau daftar `.gitignore` | `RULES.md`, `AGENTS.md` (dan `.gitignore` bila ada artefak baru) |

---

## 2. Snapshot Progres Saat Ini (2026-12-15)

- **Wave 0 (Foundation):** Selesai (`migrations/0001` .. `0005`, `seed.sql`, `situba-core`, `app` shell, Windows build). Migration `0005_security_and_relation_hardening.sql` menambahkan pengetatan `is_active` pada RLS/trigger, penguncian `INSERT` skrining untuk `kader`, trigger cascade `sync_kelurahan_kaders_supervisor()`, serta validasi parent relasi saat registrasi (status: siap dijalankan di SQL Editor Supabase live DB).
  - **Materi PDF & Flipbook 3D:** `materials.rs` + `css.rs` + `app/assets/situba-flipbook.js` (engine GPU 3D `rotateY` lokal via `include_str!`, tanpa CDN, `display: none/block` pada `.sb-leaf`/slot agar lembar lama tidak menimpa lembar baru) menghadirkan viewer Lembar Balik 3D mulus bebas glitch maju/mundur berurutan (`1, 2, 3, 4, 5, 6...` pada tampilan normal Portrait 1 halaman; `1–2, 3–4, 5–6...` langsung 2 halaman saat Fullscreen dengan `android_bridge::set_landscape_fullscreen` memutar layar Android otomatis ke *sensor-landscape*), drag pointer 1:1, panah keyboard, zoom `100%–200%`, thumbnail strip, dan tombol **Buka Lembar Balik** dengan 29 halaman `lembar-balik/page-01..29.webp` di bucket `materials`. Dalam mode **layar penuh (`fullscreen`)**, seluruh chrome UI (sidebar, topbar, bottom nav, footer, pill toolbar, thumbnail) disembunyikan sehingga hanya tampil buku flipbook penuh layar dan satu tombol tutup (`✕`) + `Esc`.
- **Wave 2 (Full 4-Role Parity & UI/UX "Glassmorphism Hijau Puskesmas"):** Selesai & terverifikasi:
  - Tampilan Glassmorphism Hijau Puskesmas selaras Laravel referensi (`../SItuba`) tanpa CDN eksternal (`app/src/ui/css.rs`, `icons.rs`, `shell.rs`).
  - **Kemitraan Wilayah:** `Kelurahan` ajukan/batalkan/lepaskan mitra (`KelurahanPuskesmasMitra`), `Puskesmas` setujui/lepaskan/lihat detail RW-RT (`KelurahanBinaanList`, `KelurahanBinaanDetail`), `Pemda` kelola/setujui/lepaskan semua kemitraan (`PartnershipList`, `PartnershipEdit`).
  - **Verifikasi Pengguna (Pemda):** Aktivasi/nonaktifkan massal per peran + detail edit lengkap `UserDetail` (`organization`, `nik`, `supervisor_id`, `kelurahan_user_id`, `rt_code`, `rw_code`, `address`, `notes`, `is_active`).
  - **Data Kader:** `KaderList` (termasuk ekspor `.xlsx` kader via `export_kaders_workbook`) & `KaderDetail` (statistik & riwayat skrining kader).
  - **Berita & Testimoni:** `NewsList`, `NewsForm`, `NewsDetail` dengan tabel `public.news_posts`, bucket `news-images`, serta alur `Publikasikan` / `Tarik Draft` (Pemda untuk semua berita; Puskesmas untuk beritanya sendiri).
  - **Registrasi Mandiri & Profil:** Layar `Register` (Pemilih peran `Kader` / `Puskesmas` / `Kelurahan`, RPC `registration_options()`, akun baru default `is_active = false`) + `ProfileView` edit `organization` & `nik` + formulir **Ganti Password** (`PUT /auth/v1/user`).
  - **Dashboard Analitik:** `Kelurahan` mendapat banner pengingat bila belum bermitra, **Top Kader Skrining**, dan **Persebaran per RW / RT** (dropdown RW); `Pemda` mendapat **Persebaran per Kelurahan** (fallback ke `MonthlyLineChart` bila kosong).
- **Wave 3 (Android Build & Native Integration):**
  - **APK Build Pipeline, Ikon Aplikasi & Split-ABI Release (`done`):** Target 64-bit `aarch64-linux-android` (`arm64-v8a`, `libmain.so` ~3,8 MB terkompresi / 10,7 MB uncompressed; skrip [`scripts/build-android.ps1`](scripts/build-android.ps1) otomatis membersihkan `jniLibs`, mengganti ikon stok Android dengan ikon SITUBA di `app/android-res/`, dan mem-package APK) + `x86_64-linux-android`, `app/Dioxus.toml` (`id.go.situba.app`, `compile_sdk = 35`, `target_sdk = 35`, `[permissions]`, `[android.raw]` `<queries>`, `assets/icon.png`), serta `[profile.release]` (`opt-level = "z"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) dengan `dx` CLI v0.7.12. Catatan: `manganis 0.7.10` hanya mendukung target Android 64-bit.
  - **Auto-Login & Native Android Bridges (`done`):**
    - Persistensi login otomatis di `state.rs` + `android_bridge.rs` (`SharedPreferences` `"situba_auth"` sinkron + file backup) menyimpan `session_json`, `profile_json` (offline fallback), dan `last_phone`; `AppInner` melakukan keep-alive refresh token tiap 5 menit dan tidak menghapus sesi pada error jaringan sementara (`Error::Http`).
    - `android_bridge.rs` + `components.rs`: penyimpanan `.xlsx` atomik via `MediaStore.Downloads` (`is_pending`, `Download/SITUBA`, nama ber-timestamp) + Share Sheet `ClipData` + fallback `getExternalFilesDir("Download")`, pemilih berkas `FileReader.readAsDataURL` WebView, pembuka tautan eksternal + fallback `Intent.ACTION_VIEW`, rotasi layar otomatis (`set_landscape_fullscreen` ke `SCREEN_ORIENTATION_SENSOR_LANDSCAPE` saat flipbook fullscreen), GPS `navigator.geolocation`, serta safe-area inset CSS (`env(safe-area-inset-*)`).
    - **UI Mobile Native Android (`<= 900px`, `done`):** `shell.rs` + `css.rs` menghadirkan Bottom Navigation Bar (5 tab per peran), *Menu Bottom Sheet*, App Bar lengket dengan tombol kembali kontekstual (`parent_screen`), auto `scrollTo(0, 0)`, gesture **Pull-to-Refresh** pasif dengan animasi tetesan air & riak AirDrop (`app/assets/situba-ptr.js` + `refresh_nonce`, `overflow-x: clip`), modal notifikasi & konfirmasi hapus **SweetAlert2** mandiri (`app/src/ui/swal.rs`), ikon mata `Eye`/`EyeOff` seragam di seluruh input password, KPI 2×2 ringkas, serta `.mobile-card-list` responsif di `screenings.rs`, `dashboard.rs`, `management.rs`, `partnerships.rs` + penyesuaian `news.rs`, `info.rs`, `materials.rs` (layar desktop `> 900px` tetap utuh).
  - **Release Signing, CI/CD & Auto-Update (`done` / `open QA`, versi `0.2.3`):**
    - Pipeline rilis multi-platform GitHub Actions ([`.github/workflows/release.yml`](.github/workflows/release.yml) + [`.github/scripts/generate_manifest.py`](.github/scripts/generate_manifest.py) + [`scripts/build-android.sh`](scripts/build-android.sh) & [`scripts/build-android.ps1`](scripts/build-android.ps1)) mem-build Android (`arm64-v8a`, `x86_64` bertanda tangan `ANDROID_KEYSTORE_*`), Windows, Linux, dan macOS beserta `manifest.json` untuk channel **`stable`** (`releases/latest/download/manifest.json`) dan **`beta`** (`releases/download/channel-beta/manifest.json`).
    - Auto-updater wajib di `core/src/updater.rs` + `app/src/updater.rs` + `app/src/ui/update_modal.rs` + kartu channel di `profile.rs`: cek otomatis saat startup & tiap 30 menit, popup pemblokir wajib update dengan unduhan streaming + verifikasi SHA-256, installer Android `FileProvider` (`id.go.situba.app.fileprovider` dimuat via `Context.getClassLoader().loadClass(...)` agar aman di thread Tokio, `REQUEST_INSTALL_PACKAGES`, `app/android-res/xml/update_file_paths.xml`) & self-replace desktop.
    - Pengujian langsung di perangkat Android fisik tetap diperlukan sebelum publikasi toko aplikasi.

---

## 3. Peta Arsitektur Cepat

- **`core/src/` (`situba-core`)**:
  - `auth.rs`: normalisasi nomor HP (`08xx` → `+628xx`), email sintetis (`{628...}@situba.invalid`).
  - `client.rs`: `SupabaseClient` (Auth, PostgREST, RPC, Storage `materials`, `screening-photos`, `avatars`, `news-images`).
  - `models.rs`: `Role`, `Profile`, `Screening`, `ScreeningInput`, `Material`, `MaterialPage`, `NewsPost`, `NewsInput`, `RegistrationOption`, `RegisterInput`.
  - `screening.rs`: 10 pertanyaan risiko, 5 pertanyaan gejala, aturan turunan `is_suspect()`.
  - `export.rs`: `export_workbook`, `export_workbook_with_kaders`, `export_kaders_workbook` (XLSX client-side).
  - `updater.rs`: `UpdateChannel` (`Stable`/`Beta`), `UpdateManifest`, perbandingan SemVer 2.0, `compute_android_version_code`, verifikasi SHA-256 & unduhan streaming.
  - `error.rs`: `Error` & pesan ramah pengguna.
- **`app/src/` (`situba` Dioxus 0.7 desktop/mobile UI)**:
  - `main.rs`, `config.rs`, `state.rs`, `updater.rs`, `android_bridge.rs`: entry point, resolusi konfigurasi (env → `config.json` → compiled default), JNI helper Android (`filesDir`, `cacheDir`, `install_apk_file` via `FileProvider`, `MediaStore.Downloads` Share Sheet, `webbrowser`), `AppContext`, session cache, dan runtime auto-updater.
  - `ui/mod.rs`, `setup.rs`, `login.rs`, `register.rs`, `shell.rs`, `swal.rs`, `update_modal.rs`: autentikasi, pendaftaran, router `Screen` dalam `Shell` + Pull-to-Refresh (`app/assets/situba-ptr.js`), modal SweetAlert CRUD, dan `MandatoryUpdateModal` pemblokir di level `Root`.
  - `ui/dashboard.rs`: KPI cards, grafik SVG & horizontal stacked bars per peran.
  - `ui/screenings.rs`: daftar skrining, pencarian, paging, form WNI/WNA, upload foto, input GPS, detail & edit.
  - `ui/partnerships.rs`: `PartnershipList`, `PartnershipEdit`, `KelurahanPuskesmasMitra`.
  - `ui/management.rs`: `KaderList`, `KaderDetail`, `KelurahanBinaanList`, `KelurahanBinaanDetail`, `UserManagement`, `UserDetail`.
  - `ui/news.rs`: `NewsList`, `NewsForm`, `NewsDetail`.
  - `ui/materials.rs`, `info.rs`, `profile.rs`, `components.rs`, `icons.rs`, `css.rs` (plus `app/assets/situba-flipbook.js` untuk engine flipbook GPU 3D).
- **`supabase/`**:
  - Project ref live: `ulscxfhztlbxgpbsaxdr` (`https://ulscxfhztlbxgpbsaxdr.supabase.co`).
  - Migrations berurutan: `0001_init.sql` .. `0005_security_and_relation_hardening.sql` (`0001`–`0004` applied; `0005` siap di-apply di SQL Editor live DB).
  - Akun demo (password `password123`): Pemda `081200000001`, Puskesmas `081200000002`, Kelurahan `081200000003`, Kader 1 `081200000004`, Kader 2 `081200000005`.

---

## 4. Perintah Verifikasi (Windows PowerShell 5.1)

Shell lingkungan ini menggunakan **Windows PowerShell 5.1** (jangan gunakan `&&` atau `||`; gunakan `;` dan cek `$LASTEXITCODE`):

```powershell
cargo test --manifest-path "d:\Coding\SItuba-rust\Cargo.toml" -p situba-core; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check --manifest-path "d:\Coding\SItuba-rust\Cargo.toml" --workspace; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo build --manifest-path "d:\Coding\SItuba-rust\Cargo.toml" -p situba; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
```

---

## 5. Pitfall & Konvensi Penting

1. **Auth & Registrasi:** Supabase Auth menggunakan email sintetis `{phone_digits}@situba.invalid` dengan `mailer_autoconfirm: true`. Akun dari `Register` dibuat oleh trigger `handle_new_user_registration()` dengan `is_active = false`, lalu `sign_up()` segera memanggil `sign_out()` jika sesi sementara terbentuk.
2. **Status Suspek TBC:** Selalu dihitung di client melalui `situba_core::screening::is_suspect` (jangan membuat kolom status tersimpan di DB).
3. **RLS Anti-Rekursi & Aktivasi:** Jangan menulis subquery langsung ke `public.profiles` di dalam policy `public.profiles` — gunakan fungsi `SECURITY DEFINER` di schema `private` (`private.current_user_role()`, `private.current_user_is_active()`, `private.is_puskesmas_kelurahan()`, `private.is_puskesmas_kader()`, `private.user_supervisor_id()`, dll.). Perubahan `kelurahan.supervisor_id` otomatis melakukan cascade ke `kader.supervisor_id` melalui trigger `sync_kelurahan_kaders_supervisor()`.
4. **Dioxus 0.7 UI Rules:**
   - Clone `AppContext` (`let ctx_res = ctx.clone();`) sebelum masuk ke closure `use_resource`, `spawn`, atau `onclick`.
   - `pick_file` di `app/src/ui/components.rs` bersifat **`async`** (`Result<Option<PickedFile>, String>`) — di desktop memakai `rfd`, di Android memakai WebView `<input type="file">` terlepas + base64; panggil dari dalam `spawn(async move { ... })`.
   - Gunakan atribut `r#type`, `r#for`, dan `view_box` pada elemen RSX.
   - Jangan gunakan `asset!()` macro (aset logo sudah di-embed via `include_bytes!` di `icons.rs`), jangan menyisipkan CDN eksternal, dan jangan memakai raw `<a href="/...">`.
