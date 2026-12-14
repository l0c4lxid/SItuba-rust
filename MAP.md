# SITUBA native rewrite — port map

**Update terakhir:** 2026-12-14  
**Goal:** Aplikasi native mandiri berbasis Rust (Dioxus 0.7 + Supabase) untuk **Windows desktop dan Android** yang menjalankan alur kerja SITUBA lintas 4 peran (**Pemda**, **Puskesmas**, **Kelurahan**, **Kader**) dengan desain *"Glassmorphism Hijau Puskesmas"*. Tanpa runtime Laravel dan tanpa integrasi WhatsApp.

Aplikasi Laravel di `../SItuba` hanya sebagai referensi historis. Seluruh kode aktif berada di root `d:\Coding\SItuba-rust` bersama `supabase/`. Lihat [`AGENTS.md`](AGENTS.md) untuk panduan cepat AI chat baru dan aturan wajib update `.md`.

## ADR index

Lihat [`DECISIONS.md`](DECISIONS.md).

| ADR | Judul |
| --- | --- |
| ADR-001 | Dioxus 0.7 as the single UI codebase |
| ADR-002 | Supabase direct from the client with RLS |
| ADR-003 | Phone number + password login; no WhatsApp |
| ADR-004 | Flatten `users` + `user_details` into `profiles` |
| ADR-005 | Online-only for v1 |
| ADR-006 | Start fresh from seed data |
| ADR-007 | v1 scope: all Kader modules *(superseded by ADR-013)* |
| ADR-008 | Drop the public website *(partially superseded by ADR-015)* |
| ADR-009 | Screening status is derived, never stored |
| ADR-010 | New Supabase accounts; no PHP password import |
| ADR-011 | Runtime configuration for Supabase URL / key |
| ADR-012 | XLSX export generated on the client |
| ADR-013 | Full 4-role feature parity (Pemda, Puskesmas, Kelurahan, Kader) |
| ADR-014 | Self-registration with inactive default, synthetic email auth, and in-app password change |
| ADR-015 | In-app Berita & Testimoni module with Supabase Storage moderation |
| ADR-016 | Self-contained Glassmorphism Hijau Puskesmas UI embedded in Rust |

---

## Units & Status Wave

Nilai status: `open`, `in progress`, `done`.

### Wave 0 — Foundation

| Unit | State | Catatan |
| --- | --- | --- |
| `supabase/migrations/0001_init.sql` | done | `profiles`, `patient_screenings`, `materials`, RLS, trigger |
| `supabase/migrations/0002_roles_and_rls.sql` | done | Multi-role RLS (`pemda`, `puskesmas`, `kelurahan`, `kader`) |
| `supabase/migrations/0003_storage_and_media.sql` | done | Buckets (`materials`, `screening-photos`, `avatars`) + RLS |
| `supabase/migrations/0004_full_feature_parity.sql` | done | `pending_supervisor_id`, RPC `registration_options()`, `handle_new_user_registration()`, `news_posts`, `news-images`, anti-recursion RLS helpers |
| `supabase/seed.sql` | done | Demo Pemda, Puskesmas Nusukan, Kelurahan Nusukan, Kader & skrining |
| `core/` (`situba-core`) | done | Auth, PostgREST, RPC, Storage client, models, screening rules, XLSX export |
| `app/` shell | done | Config resolution, session persistence, login, register, navigation shell |
| Windows build | done | `cargo check --workspace` & `cargo build -p situba` (0 error/warning) |

### Wave 1 — Kader Feature Parity

| Unit | State | Referensi Laravel |
| --- | --- | --- |
| Kader dashboard (cards, recent, charts) | done | `DashboardController` `UserRole::Kader` |
| Screening list + search + paging | done | `Kader\ScreeningController::index` |
| Screening create | done | `Kader\ScreeningController::create/store` |
| Screening detail + edit + delete | done | `show/update/destroy` |
| Screening export (XLSX) | done | `exportExcel` (`export::export_workbook_with_kaders`) |
| Materials / flipbook listing | done | `MaterialController`, `kader/materi.blade.php` |
| Puskesmas & Kelurahan/Mitra info | done | `Kader\PuskesmasController`, `Kader\KelurahanController` |
| Profile view + edit + avatar | done | `ProfileController`, `profile/edit.blade.php` |
| Photo / GPS capture on screening | done (desktop photo + manual GPS) | Upload ke bucket privat `screening-photos` + signed URL preview; GPS otomatis perangkat ditunda ke Wave 3 |

### Wave 2 — Full Multi-Role Parity & UI/UX Port

| Unit | State | Implementasi Rust |
| --- | --- | --- |
| Glassmorphism Hijau Puskesmas UI/UX & URL fixes | done | `app/src/ui/css.rs`, `icons.rs`, `shell.rs`, `materials.rs`, `core/src/client.rs` |
| Kemitraan Wilayah (Kelurahan ↔ Puskesmas ↔ Pemda) | done | `app/src/ui/partnerships.rs` (`PartnershipList`, `PartnershipEdit`, `KelurahanPuskesmasMitra`) + `management.rs` (`KelurahanBinaanList`, `KelurahanBinaanDetail`) |
| Pemda Verifikasi Pengguna CRUD & Bulk Toggle | done | `app/src/ui/management.rs` (`UserManagement`, `UserDetail`, `bulk_set_profiles_active`) |
| Data Kader Detail & Excel Export | done | `app/src/ui/management.rs` (`KaderList`, `KaderDetail`), `core/src/export.rs` (`export_kaders_workbook`) |
| Berita & Testimoni (CRUD + Cover + Publikasi/Draft) | done | `app/src/ui/news.rs` (`NewsList`, `NewsForm`, `NewsDetail`), bucket `news-images` |
| Registrasi Mandiri & Upgrade Profil (NIK, Instansi, Password) | done | `app/src/ui/register.rs`, `login.rs`, `profile.rs`, `client.rs` (`sign_up`, `update_password`) |
| Analitik Dashboard Khusus Peran (Pemda & Kelurahan) | done | `app/src/ui/dashboard.rs` (Banner kemitraan, Top Kader, RW/RT stacked bars, Persebaran per Kelurahan) |

### Wave 3 — Android

| Unit | State | Catatan / Kebutuhan |
| --- | --- | --- |
| `app/Dioxus.toml` & Android APK build (`aarch64-linux-android`) | done | APK terkompilasi via `dx bundle --android --package-types apk --no-default-features --features mobile` (`app-debug.apk`); memakai JDK 17, SDK `android-35`, `build-tools;35.0.0`, NDK `27.2.12479018` |
| Native Android file picker, external URL intent & `.xlsx` Share Sheet | open | Saat ini `pick_file` / `open_url` pada `target_os = "android"` masih placeholder di `app/src/ui/components.rs` |
| Device GPS location plugin | open | Membutuhkan izin manifest `ACCESS_FINE_LOCATION` & bridge lokasi perangkat Android |

---

## Inventaris Modul Aktif

- **`core/src/`**: `auth.rs`, `client.rs`, `error.rs`, `export.rs`, `lib.rs`, `models.rs`, `screening.rs`
- **`app/src/`**: `main.rs`, `config.rs`, `state.rs`
- **`app/src/ui/`**:
  - `mod.rs`, `setup.rs`, `login.rs`, `register.rs`, `shell.rs`
  - `dashboard.rs`, `screenings.rs`, `partnerships.rs`, `management.rs`
  - `news.rs`, `materials.rs`, `info.rs`, `profile.rs`
  - `components.rs`, `icons.rs`, `css.rs`

---

## Open Questions

- Semua konfigurasi kunci klien memakai kunci **publishable/anon** melalui env var, `config.json`, atau default `app/src/config.rs`; `service_role` key tidak pernah disimpan di kode atau git.
- Materi edukasi mendukung file PDF (`download`) dan gambar per halaman (`page` flipbook) di bucket `materials`.

## Out of Scope

- Website marketing publik, landing page SEO, `sitemap.xml`, `robots.txt`, serta halaman statis privasi/bantuan publik.
- WhatsApp Inbox/Outbox/OTP dan seluruh tabel `wa_*`.
- Queue, cache server, session PHP, serta rendering Excel di server.
- Migrasi dump database produksi lama (menggunakan skema bersih + seed).
- Sinkronisasi offline (*offline-first local DB*).
