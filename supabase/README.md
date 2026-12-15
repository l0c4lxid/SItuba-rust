# Supabase backend

Project: `ulscxfhztlbxgpbsaxdr` (`https://ulscxfhztlbxgpbsaxdr.supabase.co`).

Seluruh backend aplikasi SITUBA Rust berada di Postgres + Auth + Storage proyek Supabase ini. Klien hanya memakai **anon / publishable key**; RLS dan trigger database menjaga otorisasi per peran (`pemda`, `puskesmas`, `kelurahan`, `kader`).

## Migrations & Seed Files

Jalankan file migrasi dan seed secara berurutan:

| File | Tujuan | Status Live DB |
| --- | --- | --- |
| `migrations/0001_init.sql` | Enum `user_role`, tabel `profiles`, `patient_screenings`, `materials`, RLS awal, trigger | Applied |
| `migrations/0002_roles_and_rls.sql` | Kebijakan RLS multi-peran (`pemda`, `puskesmas`, `kelurahan`, `kader`) + helper `private` | Applied |
| `migrations/0003_storage_and_media.sql` | Bucket Storage (`materials`, `screening-photos`, `avatars`) + kebijakan akses | Applied |
| `migrations/0004_full_feature_parity.sql` | `pending_supervisor_id`, helper anti-rekursi (`private.is_puskesmas_kelurahan`, `private.user_supervisor_id`), update `guard_profile_update()`, RPC `registration_options()`, trigger `handle_new_user_registration()`, tabel `news_posts` + `guard_news_post_write()` + bucket `news-images` | Applied (`full_feature_parity`) |
| `migrations/0005_security_and_relation_hardening.sql` | Pengetatan `is_active = true` di seluruh RLS/trigger (`private.current_user_is_active()`), kunci `INSERT` skrining ke `role = 'kader'`, cascade otomatis `sync_kelurahan_kaders_supervisor()` + `private.is_puskesmas_kader()`, serta validasi relasi di `handle_new_user_registration()` | Pending apply to live DB |
| `seed-auth.sql` | Akun demo di `auth.users` & `auth.identities` (password `password123`) | Seeded |
| `seed.sql` | Profil demo, contoh skrining, dan row awal `materials` | Seeded |

### Apply via Supabase CLI

```powershell
supabase link --project-ref ulscxfhztlbxgpbsaxdr
supabase db push
supabase db execute --file seed-auth.sql
supabase db execute --file seed.sql
```

> Catatan: `seed-auth.sql` menulis langsung ke schema `auth` hanya untuk demo awal. Jangan pernah menggunakan `service_role` key di dalam aplikasi klien.

## Demo Accounts

Seluruh akun demo menggunakan password `password123`:

| Peran | Nomor Lokal | Format Auth |
| --- | --- | --- |
| Pemda | `081200000001` | `+6281200000001` |
| Puskesmas | `081200000002` | `+6281200000002` |
| Kelurahan | `081200000003` | `+6281200000003` |
| Kader 1 | `081200000004` | `+6281200000004` |
| Kader 2 | `081200000005` | `+6281200000005` |

## Auth & Self-Registration

- Aplikasi menormalisasi nomor `08xx` menjadi `+628xx` dan memakai email sintetis `{628...}@situba.invalid` pada Supabase Auth (`mailer_autoconfirm: true`).
- Halaman `Register` memanggil RPC `public.registration_options()` (tersedia untuk `anon` & `authenticated`) guna mengambil daftar Puskesmas dan Kelurahan aktif.
- Pendaftaran mandiri (`POST /auth/v1/signup`) memicu trigger `public.handle_new_user_registration()` yang otomatis membuat row di `public.profiles` dengan `is_active = false`. Klien langsung memanggil `sign_out()` bila sesi terbentuk sehingga akun baru wajib diverifikasi terlebih dahulu sebelum dapat masuk.
- Ganti password pengguna aktif dilakukan lewat `PUT /auth/v1/user`.

## Storage Buckets

| Bucket | Akses | Kegunaan |
| --- | --- | --- |
| `materials` | Public read, Pemda write | PDF panduan (`lembar-balik.pdf`) & 29 gambar halaman flipbook (`lembar-balik/page-01.webp` s.d. `page-29.webp`, `kind = 'page'`) |
| `screening-photos` | Private (signed URL) | Foto dokumentasi pasien saat skrining |
| `avatars` | Public read, own write | Foto profil pengguna |
| `news-images` | Public read, owner/Pemda write | Gambar sampul artikel `news_posts` |

## Security & RLS Notes

- **Anti-Rekursi `profiles`:** Policy pada `public.profiles` memakai helper `SECURITY DEFINER` di schema `private` (`private.current_user_role()`, `private.current_user_is_active()`, `private.is_puskesmas_kelurahan()`, `private.is_puskesmas_kader()`, `private.user_supervisor_id()`) agar tidak terjadi *infinite recursion* pada Postgres RLS.
- **Akses Berbasis `is_active = true`:** Seluruh policy RLS terautentikasi (`profiles` non-self, `patient_screenings`, `materials`, `news_posts`, dan `storage.objects`) serta trigger tulis (`guard_profile_update()`, `guard_news_post_write()`) memeriksa `private.current_user_is_active()` sehingga akun yang belum aktif atau dinonaktifkan otomatis ditolak di server (selain *self-read* pada `profiles_select` agar layar login tetap menampilkan pesan belum aktif).
- **Kunci Peran Skrining & Validasi Pendaftaran:** Policy `screenings_insert_own` mengunci `INSERT` pada `patient_screenings` khusus untuk `role = 'kader'`. Trigger `handle_new_user_registration()` memverifikasi bahwa Puskesmas/Kelurahan yang dipilih saat registrasi benar-benar aktif dan menurunkan `supervisor_id` Kader langsung dari Kelurahan-nya.
- **Cascade Kemitraan Kelurahan → Kader:** Trigger `sync_kelurahan_kaders_supervisor()` otomatis menyinkronkan `supervisor_id` seluruh Kader binaan setiap kali `supervisor_id` Kelurahan berubah (setujui/pindah/lepas mitra), didukung flag sesi internal `situba.internal_sync` + `pg_trigger_depth() > 1` di `guard_profile_update()`.
- **`guard_profile_update()`:** Mengizinkan pengguna mengubah `name`, `organization`, `nik`, `address`, `notes`, `avatar_path` (serta Kelurahan mengajukan/membatalkan `pending_supervisor_id` atau melepas `supervisor_id`); perubahan `role`, `phone`, `is_active` secara massal/verifikasi dikendalikan sesuai otoritas Pemda/Puskesmas/Kelurahan.
- **`news_posts` & `guard_news_post_write()`:** Pengguna aktif terautentikasi dapat membaca berita `published` atau miliknya sendiri; Pemda & Puskesmas dapat melihat berita relevan; hanya Pemda (semua pos) atau Puskesmas (pos miliknya sendiri) yang dapat mengubah status ke `published` atau menarik ke `pending`.
- **Status Suspek TBC:** Tidak pernah disimpan di tabel; dihitung dinamis dari 5 jawaban `gejala_*` di `situba-core`.
