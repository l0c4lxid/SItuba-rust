# SITUBA Rust App

Aplikasi native desktop Windows (dan target lanjutan Android) untuk **SITUBA** (Sistem Informasi Tuberkulosis), dibangun dengan **Rust + Dioxus 0.7** dan backend **Supabase** (Auth, Postgres RLS, Storage).

> **Referensi Lama:** Aplikasi Laravel di `../SItuba` hanya digunakan sebagai referensi fungsional dan desain. Seluruh kode aktif aplikasi native berada di direktori kerja ini (`d:\Coding\SItuba-rust`).
> **Untuk AI / Kontributor:** Baca [AGENTS.md](AGENTS.md) terlebih dahulu. Setiap perubahan kode/skema **wajib** disertai pembaruan file `.md` yang relevan.

---

## Fitur Utama (Paritas 4 Peran)

Aplikasi ini mengimplementasikan tampilan **"Glassmorphism Hijau Puskesmas"** secara mandiri (*self-contained*, tanpa CDN eksternal) serta mendukung alur kerja lengkap untuk 4 peran: **Pemda**, **Puskesmas**, **Kelurahan**, dan **Kader**.

| Modul | Peran Terkait | Ringkasan Kemampuan |
| --- | --- | --- |
| **Autentikasi & Registrasi** | Semua | Login No. HP + Password (`08xx` → `+628xx`), pendaftaran mandiri (`Register`) dengan opsi Puskesmas/Kelurahan aktif dari RPC `registration_options()`, status awal nonaktif menunggu verifikasi |
| **Dashboard Analitik** | Semua | 4 KPI cards, tren bulanan & tren suspek (SVG), banner pengingat kemitraan (Kelurahan), **Top Kader Skrining** & **Persebaran per RW/RT** interaktif (Kelurahan), serta **Persebaran per Kelurahan** (Pemda) |
| **Skrining TBC** | Kader, Kelurahan, Puskesmas, Pemda | Daftar skrining dengan pencarian & paginasi, form WNI/WNA + 10 faktor risiko + 5 gejala, upload foto ke `screening-photos`, koordinat GPS + tautan Google Maps, detail/edit/hapus, ekspor `.xlsx` |
| **Kemitraan Wilayah** | Kelurahan, Puskesmas, Pemda | Kelurahan ajukan/batalkan/lepaskan Puskesmas mitra (`KelurahanPuskesmasMitra`); Puskesmas setujui/lepaskan kelurahan binaan + detail RW/RT & skrining terurut (`KelurahanBinaanDetail`); Pemda kelola seluruh penugasan (`PartnershipList`, `PartnershipEdit`) |
| **Verifikasi Pengguna** | Pemda | Daftar pengguna lintas peran, filter & pencarian, tombol aktivasi/nonaktifkan massal per peran, serta halaman edit penuh `UserDetail` (`nik`, `organization`, `supervisor_id`, `kelurahan_user_id`, `rt_code`, `rw_code`, `address`, `notes`, `is_active`) |
| **Data Kader** | Kelurahan, Puskesmas | Daftar kader binaan, toggle aktif/nonaktif dengan sinkronisasi `supervisor_id`, halaman detail `KaderDetail` (statistik & riwayat skrining kader), dan ekspor Excel `.xlsx` kader |
| **Berita & Testimoni** | Semua | Daftar berita (`NewsList`), detail pembaca (`NewsDetail`), buat/edit beserta unggah gambar sampul ke `news-images` (`NewsForm`), serta publikasi / tarik draft (Pemda untuk semua, Puskesmas untuk beritanya sendiri) |
| **Materi Edukasi** | Semua (upload oleh Pemda) | Viewer **Lembar Balik 3D** GPU mulus berbasis `app/assets/situba-flipbook.js` (tertanam lokal tanpa CDN: urutan halaman beruntun `1, 2, 3, 4...` di Portrait 1 halaman & langsung 2 halaman `1–2, 3–4, 5–6...` sambil memutar Android otomatis ke landscape saat **Layar Penuh**, animasi `rotateY` simetris bebas glitch, drag/swipe 1:1, zoom `100%–200%`, thumbnail 29 halaman, serta layar penuh murni hanya buku + tombol tutup) + unduh/buka PDF (`materials` bucket) |
| **Profil & Keamanan Akun** | Semua | Edit nama, instansi/organisasi, NIK, alamat, catatan, unggah avatar (`avatars` bucket), formulir **Ganti Password** (dengan tombol ikon mata), serta pemilih **Channel Update (`Stable` / `Beta`)** & cek pembaruan manual |
| **Auto-Update Wajib & UX Mobile** | Semua | Pengecekan versi otomatis ke GitHub Releases (`manifest.json` bebas rate-limit), popup pembaruan wajib dengan progress bar + verifikasi SHA-256, notifikasi & konfirmasi hapus bergaya **SweetAlert2** (`swal.rs`), serta gesture **Pull-to-Refresh** (tarik ke bawah) di perangkat sentuh/Android |

---

## Struktur Direktori & Dokumentasi

| Path | Tujuan |
| --- | --- |
| `core/` (`situba-core`) | Klien Supabase Auth/PostgREST/RPC/Storage, model data, aturan skrining TB, updater manifest/SHA-256, dan generator `.xlsx` |
| `app/` (`situba`) | Aplikasi UI Dioxus 0.7 desktop/mobile (`app/src/ui/`), modul `updater.rs`, aset ikon `app/assets/` & sumber daya Android `app/android-res/` |
| `scripts/` & `.github/` | Skrip build Android ([`scripts/build-android.ps1`](scripts/build-android.ps1), [`scripts/build-android.sh`](scripts/build-android.sh)) dan workflow GitHub Actions ([`.github/workflows/release.yml`](.github/workflows/release.yml)) |
| `supabase/` | Migrasi SQL (`0001`–`0004`), seed data demo, dan panduan backend di [`supabase/README.md`](supabase/README.md) |
| [`AGENTS.md`](AGENTS.md) | Panduan cepat AI chat baru + tabel wajib update dokumentasi `.md` |
| [`MAP.md`](MAP.md) | Peta port, status setiap Wave, inventaris modul aktif, dan cakupan |
| [`DECISIONS.md`](DECISIONS.md) | Catatan Keputusan Arsitektur (`ADR-001` s.d. `ADR-018`) |
| [`GLOSSARY.md`](GLOSSARY.md) | Padanan istilah domain Laravel ↔ Rust |
| [`RULES.md`](RULES.md) | Aturan ketat pengembangan, git hygiene, RLS safety, dan verifikasi |
| [`.gitignore`](.gitignore) | Pengecualian `target/`, artefak Android, rahasia/konfigurasi lokal, cache, dan ekspor sementara |

> `text-rs/` adalah eksperimen port lama yang berdiri sendiri dan tidak termasuk dalam workspace `Cargo.toml`.

---

## Build, Test, dan Jalankan (Windows)

Membutuhkan Rust toolchain dengan target MSVC. Jalankan dari root `d:\Coding\SItuba-rust`:

```powershell
# Jalankan unit test situba-core
cargo test -p situba-core

# Cek kompilasi seluruh workspace
cargo check --workspace

# Build aplikasi desktop Windows
cargo build -p situba

# Jalankan aplikasi desktop
cargo run -p situba
```

### Build Android APK / AAB (`dx` CLI)

Membutuhkan target Rust Android 64-bit (`aarch64-linux-android`, `x86_64-linux-android`), `dx` CLI v0.7.12 (`dioxus-cli`), JDK 17, Android SDK (`platforms;android-35`, `build-tools;35.0.0`), dan Android NDK (`ndk;27.2.12479018`). Konfigurasi bundle berada di [`app/Dioxus.toml`](app/Dioxus.toml) (`target_sdk = 35`, izin `location` & `camera`, serta ikon `assets/icon.png`).

> **Catatan arsitektur:** `manganis 0.7.10` pada Dioxus 0.7 hanya mendukung target Android 64-bit (`arm64-v8a` dan `x86_64`), dan profil `[profile.release]` di [`Cargo.toml`](Cargo.toml) telah dioptimalkan untuk ukuran (`opt-level = "z"`, `lto = "thin"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).

Jalankan dari root `d:\Coding\SItuba-rust` untuk otomatis membersihkan `jniLibs`, mem-build `--release`, menyuntikkan ikon launcher SITUBA (`app/android-res/`), dan mem-package APK:

```powershell
# Build & package APK arm64-v8a dengan ikon SITUBA
powershell -ExecutionPolicy Bypass -File .\scripts\build-android.ps1 -Target aarch64-linux-android

# Build & package APK x86_64 (emulator)
powershell -ExecutionPolicy Bypass -File .\scripts\build-android.ps1 -Target x86_64-linux-android

# Android App Bundle (.aab) untuk distribusi Google Play Store (perlu keystore signing rilis)
dx bundle --android --release --package-types aab --no-default-features --features mobile
```

Kemampuan native Android yang sudah terpasang (`app/src/android_bridge.rs`, `state.rs`, `components.rs`, `css.rs`):
- **Login Otomatis & Keep-Alive:** Sesi login (`session_json`), cache profil (`profile_json`), dan nomor HP terakhir disimpan sinkron di Android `SharedPreferences` (`situba_auth`, `.commit()`) serta file sandbox (`Context.getFilesDir()`), ditambah keep-alive refresh token tiap 5 menit dan toleransi gangguan jaringan sementara agar tidak perlu login berulang.
- **Ekspor Excel Andal:** `.xlsx` bertimestamp ditulis atomik ke `MediaStore.Downloads` (`Download/SITUBA`, flag `is_pending` + fallback `getExternalFilesDir("Download")`) lalu membuka Share Sheet dengan `ClipData` + `FLAG_GRANT_READ_URI_PERMISSION`.
- **File Picker & Tautan Eksternal:** Pemilih berkas gambar/PDF memakai `FileReader.readAsDataURL` WebView (MIME `"application/pdf,image/*"`), serta pembuka Google Maps / PDF memakai Android `Intent.ACTION_VIEW` dengan deklarasi `<queries>` di manifest.
- **GPS & Tata Letak Android 15:** Tombol **"Ambil Lokasi GPS"** (`navigator.geolocation`) dan padding `env(safe-area-inset-*)` untuk layar *edge-to-edge*.
- **UI Mobile Native Android (`<= 900px`):** Navigasi bawah (*Bottom Navigation Bar* 5 tab per peran), *Menu Bottom Sheet*, app bar atas lengket dengan tombol kembali kontekstual (`parent_screen`), KPI 2×2 ringkas, dan daftar kartu mobile responsif (`.mobile-card-list`) pengganti tabel horizontal.

> **Siap Rilis Play Store:** Sebelum unggah ke Play Store, pastikan keystore rilis tetap sudah disiapkan (lihat bagian **Rilis Otomatis GitHub Actions & Channel Update** di bawah) dan lakukan QA di perangkat Android fisik.

---

## Rilis Otomatis GitHub Actions & Channel Update

Workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) otomatis mem-build dan menerbitkan rilis untuk seluruh platform (**Android `arm64-v8a` & `x86_64` APK**, **Windows `x86_64`**, **Linux `x86_64`**, dan **macOS `aarch64` & `x86_64`**), lengkap dengan `manifest.json` dan `SHA256SUMS.txt`.

### 1. Channel Update
- **Stable (default):** Mengambil `manifest.json` dari `releases/latest/download/manifest.json` (dibuat dari tag `vX.Y.Z`, misalnya `v0.2.0`).
- **Beta:** Mengambil `manifest.json` dari tag rolling `channel-beta` (`releases/download/channel-beta/manifest.json`), yang otomatis diperbarui untuk rilis pratinjau (`vX.Y.Z-beta.N`) maupun rilis stable terbaru.
- Pengguna dapat mengganti channel atau menekan **Cek Pembaruan Sekarang** di halaman **Profil Saya**, sedangkan saat versi lebih baru terdeteksi aplikasi akan menampilkan **Popup Wajib Update** sebelum dapat digunakan.
- Untuk pengujian lokal terhadap repo fork lain, set environment variable `SITUBA_UPDATE_REPO="owner/repo"`.

### 2. Setup Keystore Signing Android (Sekali Saja)
Agar APK rilis dari GitHub Actions bisa langsung dipasang menimpa APK lama tanpa harus uninstall, buat satu keystore rilis tetap lalu simpan ke **Settings → Secrets and variables → Actions** di GitHub:

```powershell
keytool -genkeypair -v -keystore situba-release.jks -alias situba -keyalg RSA -keysize 2048 -validity 10000
```

Encode file `.jks` ke base64 (Windows PowerShell):

```powershell
[Convert]::ToBase64String([IO.File]::ReadAllBytes("situba-release.jks")) | Set-Clipboard
```

Tambahkan 4 GitHub Secrets berikut (jangan pernah commit file `.jks` ke git):

| Secret | Isi |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | Hasil base64 dari file `situba-release.jks` |
| `ANDROID_KEYSTORE_PASSWORD` | Password keystore |
| `ANDROID_KEY_ALIAS` | Alias key (contoh: `situba`) |
| `ANDROID_KEY_PASSWORD` | Password key |

### 3. Cara Menerbitkan Versi Baru
1. Ubah `version` di `[workspace.package]` pada [`Cargo.toml`](Cargo.toml) (misalnya `"0.2.0"` untuk **Stable** atau `"0.2.0-beta.1"` untuk **Beta**).
2. Commit perubahan, lalu buat tag dengan awalan `v` yang persis sama dengan versi di `Cargo.toml` dan push ke GitHub:

```powershell
git add Cargo.toml
git commit -m "chore: bump version to v0.2.0"
git tag v0.2.0
git push origin main; git push origin v0.2.0
```

---

## Konfigurasi Supabase

Aplikasi membaca pengaturan Supabase secara berurutan:

1. Environment variables: `SITUBA_SUPABASE_URL` dan `SITUBA_SUPABASE_ANON_KEY`.
2. File `config.json` di direktori konfigurasi OS (`%APPDATA%\SITUBA\SITUBA\config.json`):
   ```json
   {
     "url": "https://ulscxfhztlbxgpbsaxdr.supabase.co",
     "anon_key": "sb_publishable_..."
   }
   ```
3. Nilai default bawaan di [`app/src/config.rs`](app/src/config.rs).

> **Keamanan:** Hanya kunci **anon / publishable** yang boleh berada di aplikasi klien. Jangan pernah memasukkan atau meng-commit `service_role` key ke git.

---

## Akun Demo

Seluruh akun demo menggunakan password `password123` (aplikasi menormalisasi `08xx` menjadi `+628xx` saat login):

| Peran | Nomor HP |
| --- | --- |
| Pemda | `081200000001` |
| Puskesmas | `081200000002` |
| Kelurahan | `081200000003` |
| Kader 1 | `081200000004` |
| Kader 2 | `081200000005` |

---

## Aturan Kontribusi & Dokumentasi

1. **Selalu perbarui file `.md`** setiap kali melakukan perubahan fitur, skema database, rute UI, atau konvensi proyek (lihat matriks wajib update di [`AGENTS.md`](AGENTS.md)).
2. **Jangan commit artefak build atau file sensitif** — pastikan `target/`, `config.json`, `session.json`, `.env`, `.cache/`, dan file `.xlsx` selalu terabaikan oleh [`.gitignore`](.gitignore).
3. **Verifikasi sebelum selesai** dengan menjalankan `cargo test -p situba-core`, `cargo check --workspace`, dan `cargo build -p situba`.
