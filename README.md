# SITUBA Rust app

Native Windows (and later Android) Kader app, built with Dioxus 0.7 and Supabase.

The Laravel app at the repository root is reference only. This folder is the rewrite.

## Layout

| Path | Purpose |
| --- | --- |
| `core/` | Supabase Auth/PostgREST client, models, screening rules, XLSX export |
| `app/` | Dioxus desktop UI: login, dashboard, screenings, materials, info, profile |
| `MAP.md` | Port map and scope |
| `DECISIONS.md` | Short ADRs |
| `GLOSSARY.md` | Domain terms |

`text-rs/` is an unrelated earlier experiment and is excluded from the workspace.

## Build and run (Windows)

Requires a Rust toolchain with the MSVC target.

```bat
cd rust
cargo build -p situba
cargo run -p situba
```

Tests for the backend-neutral logic:

```bat
cargo test -p situba-core
```

## Configuration

The app resolves Supabase settings in this order:

1. `SITUBA_SUPABASE_URL` and `SITUBA_SUPABASE_ANON_KEY` environment variables.
2. `config.json` in the OS config directory:
   `%APPDATA%\SITUBA\SITUBA\config.json`
   ```json
   {
     "url": "https://ulscxfhztlbxgpbsaxdr.supabase.co",
     "anon_key": "sb_publishable_..."
   }
   ```
3. Compiled defaults in `app/src/config.rs`.

Only the **anon / publishable** key belongs in the client. Never ship the service role key.

If no key is configured the app opens a setup screen instead of the login form.

## Backend

Schema, RLS and demo data live in `supabase/`. See `supabase/README.md`.

Demo accounts (password `password123`):

| Role | Phone |
| --- | --- |
| Pemda | `081200000001` |
| Puskesmas | `081200000002` |
| Kelurahan | `081200000003` |
| Kader 1 | `081200000004` |
| Kader 2 | `081200000005` |

The app normalizes `08xx` to `+628xx` before calling Supabase Auth.

## Export

The screening list exports `.xlsx` client-side with `rust_xlsxwriter`, using the same
column order and Indonesian labels as the old `ScreeningController::exportExcel`.
