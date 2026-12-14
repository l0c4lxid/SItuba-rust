-- SITUBA v1 schema.
--
-- Apply with the Supabase CLI (`supabase db push`) or paste into the SQL editor.
-- Everything the Kader app touches lives in `public`; authorization is enforced by RLS,
-- the client only carries the anon key.

create extension if not exists pgcrypto;

-- ----------------------------------------------------------------------------- enums

do $$
begin
    create type public.user_role as enum ('pemda', 'puskesmas', 'kelurahan', 'kader');
exception
    when duplicate_object then null;
end $$;

-- -------------------------------------------------------------------------- profiles

create table if not exists public.profiles (
    id                  uuid primary key references auth.users (id) on delete cascade,
    name                text not null,
    phone               text not null default '',
    role                public.user_role not null default 'kader',
    is_active           boolean not null default true,
    nik                 text,
    address             text,
    organization        text,
    notes               text,
    family_card_number  text,
    supervisor_id       uuid references public.profiles (id) on delete set null,
    kelurahan_user_id   uuid references public.profiles (id) on delete set null,
    rw_code             text,
    rt_code             text,
    created_at          timestamptz not null default now(),
    updated_at          timestamptz not null default now()
);

create index if not exists profiles_role_active_idx
    on public.profiles (role, is_active);

-- ---------------------------------------------------------------- patient screenings

create table if not exists public.patient_screenings (
    id                        uuid primary key default gen_random_uuid(),
    kader_id                  uuid not null references public.profiles (id) on delete cascade,
    patient_is_wni            boolean not null default true,
    patient_name              text not null,
    patient_nik               text,
    patient_phone             text,
    patient_address           text not null default '',
    patient_gender            text,
    patient_birth_place       text,
    patient_birth_date        date,
    patient_age               integer,
    patient_address_ktp       text,
    patient_address_domisili  text,
    patient_address_rt        text,
    patient_address_rw        text,
    patient_address_kelurahan text,
    patient_weight            double precision,
    patient_height            double precision,
    answers                   jsonb not null default '{}'::jsonb,
    notes                     text,
    latitude                  double precision,
    longitude                 double precision,
    created_at                timestamptz not null default now(),
    updated_at                timestamptz not null default now()
);

create index if not exists patient_screenings_kader_created_idx
    on public.patient_screenings (kader_id, created_at desc);
create index if not exists patient_screenings_kader_area_idx
    on public.patient_screenings (kader_id, patient_address_kelurahan, patient_address_rw, patient_address_rt);

-- ------------------------------------------------------------------------- materials

create table if not exists public.materials (
    id          uuid primary key default gen_random_uuid(),
    title       text not null,
    description text,
    url         text not null,
    kind        text not null default 'download',
    sort_order  integer not null default 0,
    created_at  timestamptz not null default now(),
    updated_at  timestamptz not null default now()
);

-- --------------------------------------------------------------------------- triggers

create or replace function public.touch_updated_at()
returns trigger
language plpgsql
as $$
begin
    new.updated_at := now();
    return new;
end;
$$;

drop trigger if exists profiles_touch_updated_at on public.profiles;
create trigger profiles_touch_updated_at
    before update on public.profiles
    for each row execute function public.touch_updated_at();

drop trigger if exists patient_screenings_touch_updated_at on public.patient_screenings;
create trigger patient_screenings_touch_updated_at
    before update on public.patient_screenings
    for each row execute function public.touch_updated_at();

drop trigger if exists materials_touch_updated_at on public.materials;
create trigger materials_touch_updated_at
    before update on public.materials
    for each row execute function public.touch_updated_at();

-- A Kader may edit their own name, address and notes, but never their role, phone,
-- active flag or reporting links. Administrators (service role) bypass this guard.
create or replace function public.guard_profile_update()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
declare
    jwt_role text := coalesce(
        nullif(current_setting('request.jwt.claims', true), '')::jsonb ->> 'role',
        ''
    );
begin
    if auth.uid() is not null and auth.uid() = new.id and jwt_role <> 'service_role' then
        if new.role is distinct from old.role
            or new.phone is distinct from old.phone
            or new.is_active is distinct from old.is_active
            or new.nik is distinct from old.nik
            or new.family_card_number is distinct from old.family_card_number
            or new.organization is distinct from old.organization
            or new.supervisor_id is distinct from old.supervisor_id
            or new.kelurahan_user_id is distinct from old.kelurahan_user_id
            or new.rw_code is distinct from old.rw_code
            or new.rt_code is distinct from old.rt_code then
            raise exception 'Hanya administrator yang dapat mengubah peran, nomor HP, status, atau wilayah akun.'
                using errcode = '42501';
        end if;
    end if;
    return new;
end;
$$;

drop trigger if exists profiles_guard_update on public.profiles;
create trigger profiles_guard_update
    before update on public.profiles
    for each row execute function public.guard_profile_update();

-- -------------------------------------------------------------------------------- RLS

alter table public.profiles enable row level security;
alter table public.patient_screenings enable row level security;
alter table public.materials enable row level security;

-- Profiles: own row, plus active puskesmas/kelurahan rows. The Kader form needs the
-- kelurahan dropdown and the info screens need the supervisor/kelurahan profile.
drop policy if exists profiles_select on public.profiles;
create policy profiles_select on public.profiles
    for select to authenticated
    using (
        id = auth.uid()
        or (is_active and role in ('puskesmas', 'kelurahan'))
    );

drop policy if exists profiles_update_own on public.profiles;
create policy profiles_update_own on public.profiles
    for update to authenticated
    using (id = auth.uid())
    with check (id = auth.uid());

-- Screenings: a Kader sees and changes only their own rows.
drop policy if exists screenings_select_own on public.patient_screenings;
create policy screenings_select_own on public.patient_screenings
    for select to authenticated
    using (kader_id = auth.uid());

drop policy if exists screenings_insert_own on public.patient_screenings;
create policy screenings_insert_own on public.patient_screenings
    for insert to authenticated
    with check (kader_id = auth.uid());

drop policy if exists screenings_update_own on public.patient_screenings;
create policy screenings_update_own on public.patient_screenings
    for update to authenticated
    using (kader_id = auth.uid())
    with check (kader_id = auth.uid());

drop policy if exists screenings_delete_own on public.patient_screenings;
create policy screenings_delete_own on public.patient_screenings
    for delete to authenticated
    using (kader_id = auth.uid());

-- Materials are read-only for signed-in users; admins write with the service role.
drop policy if exists materials_select on public.materials;
create policy materials_select on public.materials
    for select to authenticated
    using (true);

-- ----------------------------------------------------------------------------- grants

grant usage on schema public to anon, authenticated;
grant select on public.profiles to authenticated;
grant update (name, address, notes) on public.profiles to authenticated;
grant select, insert, update, delete on public.patient_screenings to authenticated;
grant select on public.materials to authenticated;

-- ------------------------------------------------------------------ storage: materials

insert into storage.buckets (id, name, public)
values ('materials', 'materials', true)
on conflict (id) do update set public = true;

drop policy if exists "materials public read" on storage.objects;
create policy "materials public read" on storage.objects
    for select to public
    using (bucket_id = 'materials');
