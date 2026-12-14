# Supabase backend

Project: `ulscxfhztlbxgpbsaxdr` (`https://ulscxfhztlbxgpbsaxdr.supabase.co`).

Everything the Kader app needs is in `public`. The app connects directly with the anon
(publishable) key; RLS decides what each signed-in user can read or change.

## Files

| File | Purpose |
| --- | --- |
| `migrations/0001_init.sql` | Enums, tables, triggers, RLS policies, grants, `materials` bucket |
| `seed-auth.sql` | Demo `auth.users` + phone identities (password `password123`) |
| `seed.sql` | Demo profiles, screenings, material row (run after `seed-auth.sql`) |

## Apply

Use the Supabase CLI from this folder:

```bat
supabase link --project-ref ulscxfhztlbxgpbsaxdr
supabase db push
supabase db execute --file seed-auth.sql
supabase db execute --file seed.sql
```

Or paste the three files into the Studio SQL editor **in this order**:

1. `migrations/0001_init.sql`
2. `seed-auth.sql`
3. `seed.sql`

`seed-auth.sql` writes to the `auth` schema directly. That is acceptable for a trusted
demo seed. For real accounts, create the auth user with the Admin API or the dashboard and
insert the matching `public.profiles` row; never ship the service role key in the app.

## Accounts

All demo accounts use the password `password123`.

| Role | Local phone | Auth phone |
| --- | --- | --- |
| Pemda | `081200000001` | `+6281200000001` |
| Puskesmas | `081200000002` | `+6281200000002` |
| Kelurahan | `081200000003` | `+6281200000003` |
| Kader RW 001 | `081200000004` | `+6281200000004` |
| Kader RW 001 | `081200000005` | `+6281200000005` |

The app normalizes `08xx` to `+628xx` before calling `auth/v1/token?grant_type=password`.

## Auth settings

- Phone provider must allow password sign-in. Email sign-in is not used.
- Phone confirmation is already set on the seeded users, so no SMS/OTP is sent.
- Self-registration is not exposed by the app.

## Storage

The migration creates a public `materials` bucket. Upload the Laravel PDF:

```bat
supabase storage cp "..\public\pdf\Lembar balik.pdf" ss:///materials/lembar-balik.pdf
```

`seed.sql` points the demo material row at
`https://ulscxfhztlbxgpbsaxdr.supabase.co/storage/v1/object/public/materials/lembar-balik.pdf`.
Change the row if you upload a different file.

## Client key

Copy the project URL and the **anon / publishable** key into the app config described in
`../README.md`. The service role key is never used by the client.

## Security notes

- `patient_screenings` is readable and writable only by the Kader who owns the row
  (`kader_id = auth.uid()`).
- `profiles` exposes the signed-in user's own row plus active Puskesmas/Kelurahan rows
  (needed for the Kelurahan dropdown and info screens).
- A trigger blocks a non-service-role user from changing their own role, phone, active
  flag, NIK, family card, organization or reporting links.
- Screening status is not stored. `Suspek TBC` is computed from the 5 `gejala_*` answers.
