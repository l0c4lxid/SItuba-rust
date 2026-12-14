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
