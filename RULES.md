# Project Rules

Aturan perilaku & teknis yang harus selalu dijaga pada proyek `SItuba-rust`.

## 1. Dokumentasi Wajib Selalu Sinkron
- Setiap perubahan fitur, UI, rute, skema SQL, konfigurasi, atau aturan kerja **wajib** diikuti pembaruan file `.md` terkait (`README.md`, `MAP.md`, `AGENTS.md`, `DECISIONS.md`, `GLOSSARY.md`, `RULES.md`, `supabase/README.md`) sebelum tugas dinyatakan selesai. Lihat matriks di [`AGENTS.md`](AGENTS.md).

## 2. Git Hygiene & Keamanan
- Jangan pernah melacak atau meng-commit direktori build (`target/`), file rahasia (`.env`, `*service_role*`, `*.key`, `*.pem`), konfigurasi/sesi runtime lokal (`config.json`, `session.json`), cache (`.cache/`), maupun file ekspor (`.xlsx`, `.csv`). Pastikan [`.gitignore`](.gitignore) selalu mutakhir.
- Hanya gunakan **anon / publishable key** di aplikasi klien (`app/src/config.rs`).

## 3. Arsitektur UI & Supabase
- **Self-contained UI:** Jangan menambahkan link CDN eksternal (`fonts.googleapis.com`, `cdn.*`) atau raw HTML `<a href="/...">` relatif. Semua CSS, SVG ikon, dan logo sudah di-embed di binary `situba`.
- **Anti-Rekursi RLS:** Kebijakan RLS pada `public.profiles` tidak boleh melakukan subquery langsung ke `public.profiles`; gunakan fungsi `SECURITY DEFINER` di schema `private`.
- **Status Suspek TBC:** Selalu diturunkan di `situba_core::screening::is_suspect`; jangan menyimpan kolom status suspek terpisah di Postgres.
- **Dioxus 0.7 Safety:** Clone `AppContext` sebelum masuk closure `use_resource`/`spawn`/`onclick`; gunakan `r#type`, `r#for`, `view_box`; ingat bahwa `components::pick_file` dan `components::request_gps_location` bersifat **`async`** (panggil di dalam `spawn`).

## 4. Verifikasi Wajib Sebelum Selesai (Windows PowerShell 5.1)
- Setiap perubahan kode Rust harus diverifikasi dengan:
  - `cargo test -p situba-core`
  - `cargo check --workspace`
  - `cargo build -p situba`

## 5. Aturan Eksperimen `text-rs` (Historis)
- Do not cut over (enable) a unit whose bench speedup is below 1: it is slower as its callers call it. `app/Text/compress_whitespace` measured 0.096x (379 ns in PHP `preg_replace` vs 3927 ns across the FFI bridge), so it stays gated and off; a leaf function whose whole job is one `preg_replace` cannot pay for a JSON round trip per call. Port a bigger unit (the function together with its callers) instead, so one call does more work.
