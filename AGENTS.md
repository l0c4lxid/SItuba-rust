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

## 2. Snapshot Progres Saat Ini (2026-12-14)

- **Wave 0 (Foundation):** Selesai (`migrations/0001` .. `0004`, `seed.sql`, `situba-core`, `app` shell, Windows build).
- **Wave 1 (Kader Feature Parity):** Selesai (Dashboard, CRUD Skrining + foto + GPS + ekspor `.xlsx`, Materi PDF & flipbook, Profil & info mitra).
- **Wave 2 (Full 4-Role Parity & UI/UX "Glassmorphism Hijau Puskesmas"):** Selesai & terverifikasi:
  - Tampilan Glassmorphism Hijau Puskesmas selaras Laravel referensi (`../SItuba`) tanpa CDN eksternal (`app/src/ui/css.rs`, `icons.rs`, `shell.rs`).
  - **Kemitraan Wilayah:** `Kelurahan` ajukan/batalkan/lepaskan mitra (`KelurahanPuskesmasMitra`), `Puskesmas` setujui/lepaskan/lihat detail RW-RT (`KelurahanBinaanList`, `KelurahanBinaanDetail`), `Pemda` kelola/setujui/lepaskan semua kemitraan (`PartnershipList`, `PartnershipEdit`).
  - **Verifikasi Pengguna (Pemda):** Aktivasi/nonaktifkan massal per peran + detail edit lengkap `UserDetail` (`organization`, `nik`, `supervisor_id`, `kelurahan_user_id`, `rt_code`, `rw_code`, `address`, `notes`, `is_active`).
  - **Data Kader:** `KaderList` (termasuk ekspor `.xlsx` kader via `export_kaders_workbook`) & `KaderDetail` (statistik & riwayat skrining kader).
  - **Berita & Testimoni:** `NewsList`, `NewsForm`, `NewsDetail` dengan tabel `public.news_posts`, bucket `news-images`, serta alur `Publikasikan` / `Tarik Draft` (Pemda untuk semua berita; Puskesmas untuk beritanya sendiri).
  - **Registrasi Mandiri & Profil:** Layar `Register` (Pemilih peran `Kader` / `Puskesmas` / `Kelurahan`, RPC `registration_options()`, akun baru default `is_active = false`) + `ProfileView` edit `organization` & `nik` + formulir **Ganti Password** (`PUT /auth/v1/user`).
  - **Dashboard Analitik:** `Kelurahan` mendapat banner pengingat bila belum bermitra, **Top Kader Skrining**, dan **Persebaran per RW / RT** (dropdown RW); `Pemda` mendapat **Persebaran per Kelurahan** (fallback ke `MonthlyLineChart` bila kosong).
- **Wave 3 (Android Build & Native Plugins):**
  - **APK Build Pipeline (`done`):** Target `aarch64-linux-android` + `x86_64-linux-android`, `app/Dioxus.toml` (`id.go.situba.app`), dan build via `dx` CLI v0.7.12 (`dx bundle --android --package-types apk --no-default-features --features mobile --target aarch64-linux-android`) telah berhasil menghasilkan `target\dx\situba\debug\android\app\app\build\outputs\apk\debug\app-debug.apk`.
  - **Native Android Plugins (`open`):** Pemilih file Android (`pick_file`), pembuka tautan eksternal (`open_url` / Android Intent), Share Sheet untuk ekspor `.xlsx` dari sandbox, serta plugin GPS perangkat (`ACCESS_FINE_LOCATION`) masih menjadi tindak lanjut Wave 3.

---

## 3. Peta Arsitektur Cepat

- **`core/src/` (`situba-core`)**:
  - `auth.rs`: normalisasi nomor HP (`08xx` → `+628xx`), email sintetis (`{628...}@situba.invalid`).
  - `client.rs`: `SupabaseClient` (Auth, PostgREST, RPC, Storage `materials`, `screening-photos`, `avatars`, `news-images`).
  - `models.rs`: `Role`, `Profile`, `Screening`, `ScreeningInput`, `Material`, `MaterialPage`, `NewsPost`, `NewsInput`, `RegistrationOption`, `RegisterInput`.
  - `screening.rs`: 10 pertanyaan risiko, 5 pertanyaan gejala, aturan turunan `is_suspect()`.
  - `export.rs`: `export_workbook`, `export_workbook_with_kaders`, `export_kaders_workbook` (XLSX client-side).
  - `error.rs`: `Error` & pesan ramah pengguna.
- **`app/src/` (`situba` Dioxus 0.7 desktop/mobile UI)**:
  - `main.rs`, `config.rs`, `state.rs`: entry point, resolusi konfigurasi (env → `config.json` → compiled default), `AppContext` & session cache.
  - `ui/mod.rs`, `setup.rs`, `login.rs`, `register.rs`, `shell.rs`: autentikasi, pendaftaran, dan router `Screen` dalam `Shell`.
  - `ui/dashboard.rs`: KPI cards, grafik SVG & horizontal stacked bars per peran.
  - `ui/screenings.rs`: daftar skrining, pencarian, paging, form WNI/WNA, upload foto, input GPS, detail & edit.
  - `ui/partnerships.rs`: `PartnershipList`, `PartnershipEdit`, `KelurahanPuskesmasMitra`.
  - `ui/management.rs`: `KaderList`, `KaderDetail`, `KelurahanBinaanList`, `KelurahanBinaanDetail`, `UserManagement`, `UserDetail`.
  - `ui/news.rs`: `NewsList`, `NewsForm`, `NewsDetail`.
  - `ui/materials.rs`, `info.rs`, `profile.rs`, `components.rs`, `icons.rs`, `css.rs`.
- **`supabase/`**:
  - Project ref live: `ulscxfhztlbxgpbsaxdr` (`https://ulscxfhztlbxgpbsaxdr.supabase.co`).
  - Migrations terpasang berurutan: `0001_init.sql` .. `0004_full_feature_parity.sql`.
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
3. **RLS Anti-Rekursi:** Jangan menulis subquery langsung ke `public.profiles` di dalam policy `public.profiles` — gunakan fungsi `SECURITY DEFINER` di schema `private` (`private.is_pemda()`, `private.is_puskesmas_kelurahan()`, `private.user_supervisor_id()`, dll.).
4. **Dioxus 0.7 UI Rules:**
   - Clone `AppContext` (`let ctx_res = ctx.clone();`) sebelum masuk ke closure `use_resource`, `spawn`, atau `onclick`.
   - `pick_file` di `app/src/ui/components.rs` bersifat **sinkron** (`Result<Option<PickedFile>, String>`), bukan `async`.
   - Gunakan atribut `r#type`, `r#for`, dan `view_box` pada elemen RSX.
   - Jangan gunakan `asset!()` macro (aset logo sudah di-embed via `include_bytes!` di `icons.rs`), jangan menyisipkan CDN eksternal, dan jangan memakai raw `<a href="/...">`.
