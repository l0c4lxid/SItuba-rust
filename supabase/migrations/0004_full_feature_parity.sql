-- Full feature parity with Laravel SITUBA:
-- - Partnership workflow (pending_supervisor_id + Puskesmas/Kelurahan/Pemda transitions)
-- - Helper private.is_puskesmas_kelurahan to prevent RLS recursion
-- - Self-registration RPC (registration_options) + auth.users trigger (handle_new_user_registration)
-- - News & Testimonials module (public.news_posts + news-images storage bucket)

-- ------------------------------------------------------------------ 1. profiles partnership column
alter table public.profiles
    add column if not exists pending_supervisor_id uuid references public.profiles (id) on delete set null;

create index if not exists profiles_pending_supervisor_idx
    on public.profiles (pending_supervisor_id);

grant update (
    name,
    address,
    notes,
    is_active,
    organization,
    nik,
    family_card_number,
    supervisor_id,
    pending_supervisor_id,
    kelurahan_user_id,
    rw_code,
    rt_code,
    avatar_path
) on public.profiles to authenticated;

-- ------------------------------------------------------------------ 2. RLS helper (no recursion)
create or replace function private.is_puskesmas_kelurahan(kel_id uuid, pusk_id uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
    select exists (
        select 1
        from public.profiles
        where id = kel_id
          and role = 'kelurahan'
          and supervisor_id = pusk_id
    );
$$;

grant execute on function private.is_puskesmas_kelurahan(uuid, uuid) to authenticated;

create or replace function private.user_supervisor_id(uid uuid)
returns uuid
language sql
stable
security definer
set search_path = ''
as $$
    select supervisor_id from public.profiles where id = uid;
$$;

grant execute on function private.user_supervisor_id(uuid) to authenticated;

-- ------------------------------------------------------------------ 3. guard_profile_update()
create or replace function public.guard_profile_update()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
    jwt_role text := coalesce(
        nullif(current_setting('request.jwt.claims', true), '')::jsonb ->> 'role',
        ''
    );
    caller_id uuid := (select auth.uid());
    caller_role public.user_role := private.current_user_role();
    caller_sup uuid;
begin
    if caller_id is null or jwt_role = 'service_role' then
        return new;
    end if;

    -- Self-edit branch (note: Pemda editing self also enters here, preventing self-deactivation)
    if caller_id = new.id then
        if new.role is distinct from old.role
            or new.phone is distinct from old.phone
            or new.is_active is distinct from old.is_active
            or new.family_card_number is distinct from old.family_card_number
            or new.kelurahan_user_id is distinct from old.kelurahan_user_id
            or new.rw_code is distinct from old.rw_code
            or new.rt_code is distinct from old.rt_code then
            raise exception 'Hanya administrator yang dapat mengubah peran, nomor HP, status, atau wilayah akun.'
                using errcode = '42501';
        end if;

        if old.role = 'kelurahan' then
            if (new.supervisor_id is distinct from old.supervisor_id)
                or (new.pending_supervisor_id is distinct from old.pending_supervisor_id) then
                -- Allowed self partnership actions for Kelurahan:
                -- 1) Requesting partnership when unlinked (supervisor stays null)
                -- 2) Detaching active or pending partnership (both become null)
                if not (
                    (old.supervisor_id is null and new.supervisor_id is null)
                    or (new.supervisor_id is null and new.pending_supervisor_id is null)
                ) then
                    raise exception 'Kelurahan hanya dapat mengajukan atau melepas kemitraan puskesmas.'
                        using errcode = '42501';
                end if;
            end if;
        else
            if new.supervisor_id is distinct from old.supervisor_id
                or new.pending_supervisor_id is distinct from old.pending_supervisor_id then
                raise exception 'Hanya administrator yang dapat mengubah puskesmas pembina.'
                    using errcode = '42501';
            end if;
        end if;

        return new;
    end if;

    -- Pemda managing other users
    if caller_role = 'pemda' then
        if new.role is distinct from old.role or new.phone is distinct from old.phone then
            raise exception 'Peran dan nomor HP tidak dapat diubah dari aplikasi.'
                using errcode = '42501';
        end if;
        return new;
    end if;

    -- Puskesmas managing Kadernya or Kelurahan Binaan / Pending Request
    if caller_role = 'puskesmas' then
        if old.role = 'kader'
            and (
                old.supervisor_id = caller_id
                or private.is_puskesmas_kelurahan(old.kelurahan_user_id, caller_id)
            ) then
            if new.name is distinct from old.name
                or new.phone is distinct from old.phone
                or new.role is distinct from old.role
                or new.nik is distinct from old.nik
                or new.address is distinct from old.address
                or new.organization is distinct from old.organization
                or new.notes is distinct from old.notes
                or new.family_card_number is distinct from old.family_card_number
                or new.pending_supervisor_id is distinct from old.pending_supervisor_id
                or new.kelurahan_user_id is distinct from old.kelurahan_user_id
                or new.rw_code is distinct from old.rw_code
                or new.rt_code is distinct from old.rt_code
                or new.avatar_path is distinct from old.avatar_path then
                raise exception 'Anda hanya dapat mengubah status aktif kader binaan.'
                    using errcode = '42501';
            end if;

            if new.supervisor_id is distinct from old.supervisor_id then
                if not (old.supervisor_id is null and new.is_active = true and new.supervisor_id = caller_id) then
                    raise exception 'Anda hanya dapat menautkan kader binaan saat mengaktifkan.'
                        using errcode = '42501';
                end if;
            end if;
            return new;
        end if;

        if old.role = 'kelurahan'
            and (old.supervisor_id = caller_id or old.pending_supervisor_id = caller_id) then
            if new.name is distinct from old.name
                or new.phone is distinct from old.phone
                or new.role is distinct from old.role
                or new.is_active is distinct from old.is_active
                or new.nik is distinct from old.nik
                or new.address is distinct from old.address
                or new.organization is distinct from old.organization
                or new.notes is distinct from old.notes
                or new.family_card_number is distinct from old.family_card_number
                or new.kelurahan_user_id is distinct from old.kelurahan_user_id
                or new.rw_code is distinct from old.rw_code
                or new.rt_code is distinct from old.rt_code
                or new.avatar_path is distinct from old.avatar_path then
                raise exception 'Puskesmas hanya dapat menyetujui atau melepas kemitraan kelurahan.'
                    using errcode = '42501';
            end if;

            if not (
                (old.pending_supervisor_id = caller_id and new.supervisor_id = caller_id and new.pending_supervisor_id is null)
                or (old.supervisor_id = caller_id and new.supervisor_id is null and new.pending_supervisor_id is null)
            ) then
                raise exception 'Perubahan kemitraan kelurahan tidak valid.'
                    using errcode = '42501';
            end if;
            return new;
        end if;
    end if;

    -- Kelurahan managing Kadernya
    if caller_role = 'kelurahan'
        and old.role = 'kader'
        and old.kelurahan_user_id = caller_id then
        if new.name is distinct from old.name
            or new.phone is distinct from old.phone
            or new.role is distinct from old.role
            or new.nik is distinct from old.nik
            or new.address is distinct from old.address
            or new.organization is distinct from old.organization
            or new.notes is distinct from old.notes
            or new.family_card_number is distinct from old.family_card_number
            or new.pending_supervisor_id is distinct from old.pending_supervisor_id
            or new.kelurahan_user_id is distinct from old.kelurahan_user_id
            or new.rw_code is distinct from old.rw_code
            or new.rt_code is distinct from old.rt_code
            or new.avatar_path is distinct from old.avatar_path then
            raise exception 'Anda hanya dapat mengubah status aktif kader binaan.'
                using errcode = '42501';
        end if;

        if new.supervisor_id is distinct from old.supervisor_id then
            caller_sup := private.user_supervisor_id(caller_id);
            if not (old.supervisor_id is null and new.is_active = true and new.supervisor_id is not distinct from caller_sup) then
                raise exception 'Anda hanya dapat menyelaraskan puskesmas induk saat mengaktifkan kader.'
                    using errcode = '42501';
            end if;
        end if;
        return new;
    end if;

    raise exception 'Anda tidak memiliki izin untuk mengubah profil ini.'
        using errcode = '42501';
end;
$$;

revoke execute on function public.guard_profile_update() from public, anon, authenticated;

-- ------------------------------------------------------------------ 4. Updated RLS policies
alter policy profiles_select on public.profiles
    using (
        id = (select auth.uid())
        or (is_active and role in ('puskesmas', 'kelurahan'))
        or (select private.current_user_role()) = 'pemda'
        or (
            (select private.current_user_role()) = 'puskesmas'
            and (
                supervisor_id = (select auth.uid())
                or pending_supervisor_id = (select auth.uid())
                or (role = 'kader' and private.is_puskesmas_kelurahan(kelurahan_user_id, (select auth.uid())))
            )
        )
        or (
            (select private.current_user_role()) = 'kelurahan'
            and kelurahan_user_id = (select auth.uid())
        )
    );

alter policy profiles_update_own on public.profiles
    using (
        id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
        or (
            (select private.current_user_role()) = 'puskesmas'
            and (
                (role = 'kader' and (supervisor_id = (select auth.uid()) or private.is_puskesmas_kelurahan(kelurahan_user_id, (select auth.uid()))))
                or (role = 'kelurahan' and (supervisor_id = (select auth.uid()) or pending_supervisor_id = (select auth.uid())))
            )
        )
        or (
            (select private.current_user_role()) = 'kelurahan'
            and role = 'kader'
            and kelurahan_user_id = (select auth.uid())
        )
    )
    with check (
        id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
        or (
            (select private.current_user_role()) = 'puskesmas'
            and (
                (role = 'kader' and (supervisor_id = (select auth.uid()) or private.is_puskesmas_kelurahan(kelurahan_user_id, (select auth.uid()))))
                or (role = 'kelurahan' and (supervisor_id = (select auth.uid()) or pending_supervisor_id = (select auth.uid()) or (supervisor_id is null and pending_supervisor_id is null)))
            )
        )
        or (
            (select private.current_user_role()) = 'kelurahan'
            and role = 'kader'
            and kelurahan_user_id = (select auth.uid())
        )
    );

alter policy screenings_select_own on public.patient_screenings
    using (
        kader_id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
        or (
            (select private.current_user_role()) = 'puskesmas'
            and exists (
                select 1 from public.profiles k
                where k.id = patient_screenings.kader_id
                  and (
                      k.supervisor_id = (select auth.uid())
                      or private.is_puskesmas_kelurahan(k.kelurahan_user_id, (select auth.uid()))
                  )
            )
        )
        or (
            (select private.current_user_role()) = 'kelurahan'
            and exists (
                select 1 from public.profiles k
                where k.id = patient_screenings.kader_id
                  and k.kelurahan_user_id = (select auth.uid())
            )
        )
    );

-- ------------------------------------------------------------------ 5. Registration RPC & Auth trigger
create or replace function public.registration_options()
returns table (
    id uuid,
    name text,
    organization text,
    role public.user_role,
    supervisor_id uuid
)
language sql
stable
security definer
set search_path = ''
as $$
    select p.id, p.name, p.organization, p.role, p.supervisor_id
    from public.profiles p
    where p.is_active = true
      and p.role in ('puskesmas', 'kelurahan')
    order by p.role asc, p.name asc;
$$;

grant execute on function public.registration_options() to anon, authenticated;

create or replace function public.handle_new_user_registration()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
    meta jsonb := coalesce(new.raw_user_meta_data, '{}'::jsonb);
    role_text text := lower(coalesce(meta ->> 'role', ''));
    target_role public.user_role;
    kel_id uuid;
    sup_id uuid;
    raw_phone text := coalesce(nullif(meta ->> 'phone', ''), new.phone, '');
    display_name text := nullif(trim(coalesce(meta ->> 'name', '')), '');
begin
    if coalesce(meta ->> 'self_register', '') <> 'true' then
        return new;
    end if;

    if role_text not in ('kader', 'puskesmas', 'kelurahan') then
        raise exception 'Peran registrasi tidak valid.' using errcode = '22023';
    end if;
    target_role := role_text::public.user_role;

    if display_name is null then
        display_name := 'Pengguna SITUBA';
    end if;

    kel_id := nullif(trim(coalesce(meta ->> 'kelurahan_user_id', '')), '')::uuid;
    sup_id := nullif(trim(coalesce(meta ->> 'supervisor_id', '')), '')::uuid;

    if target_role = 'kader' and kel_id is not null and sup_id is null then
        select p.supervisor_id into sup_id
        from public.profiles p
        where p.id = kel_id and p.role = 'kelurahan';
    end if;

    insert into public.profiles (
        id,
        name,
        phone,
        role,
        is_active,
        organization,
        address,
        supervisor_id,
        kelurahan_user_id,
        rw_code,
        rt_code
    )
    values (
        new.id,
        display_name,
        raw_phone,
        target_role,
        false,
        nullif(trim(coalesce(meta ->> 'organization', '')), ''),
        nullif(trim(coalesce(meta ->> 'address', '')), ''),
        sup_id,
        kel_id,
        nullif(trim(coalesce(meta ->> 'rw_code', '')), ''),
        nullif(trim(coalesce(meta ->> 'rt_code', '')), '')
    )
    on conflict (id) do nothing;

    return new;
end;
$$;

drop trigger if exists on_auth_user_created_situba on auth.users;
create trigger on_auth_user_created_situba
    after insert on auth.users
    for each row execute function public.handle_new_user_registration();

-- ------------------------------------------------------------------ 6. News Posts & Storage
create table if not exists public.news_posts (
    id           uuid primary key default gen_random_uuid(),
    user_id      uuid not null references public.profiles (id) on delete cascade,
    title        text not null,
    content      text not null,
    image_path   text,
    status       text not null default 'pending' check (status in ('pending', 'published')),
    published_at timestamptz,
    published_by uuid references public.profiles (id) on delete set null,
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now()
);

create index if not exists news_posts_user_created_idx
    on public.news_posts (user_id, created_at desc);
create index if not exists news_posts_status_published_idx
    on public.news_posts (status, published_at desc);

drop trigger if exists news_posts_touch_updated_at on public.news_posts;
create trigger news_posts_touch_updated_at
    before update on public.news_posts
    for each row execute function public.touch_updated_at();

create or replace function public.guard_news_post_write()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
    jwt_role text := coalesce(
        nullif(current_setting('request.jwt.claims', true), '')::jsonb ->> 'role',
        ''
    );
    caller_id uuid := (select auth.uid());
    caller_role public.user_role := private.current_user_role();
begin
    if caller_id is null or jwt_role = 'service_role' then
        return new;
    end if;

    if tg_op = 'INSERT' then
        if caller_role <> 'pemda' and new.status <> 'pending' then
            new.status := 'pending';
            new.published_at := null;
            new.published_by := null;
        end if;
        return new;
    end if;

    if caller_role = 'pemda' then
        return new;
    end if;

    -- Non-Pemda: only owner reaches here via RLS
    if old.status = 'published' and (
        new.title is distinct from old.title
        or new.content is distinct from old.content
        or new.image_path is distinct from old.image_path
    ) then
        raise exception 'Hanya Pemda yang dapat mengubah berita terpublikasi.'
            using errcode = '42501';
    end if;

    if new.status is distinct from old.status then
        if caller_role <> 'puskesmas' then
            raise exception 'Hanya Pemda atau Puskesmas pemilik yang dapat menerbitkan berita.'
                using errcode = '42501';
        end if;
    end if;

    return new;
end;
$$;

drop trigger if exists news_posts_guard_write on public.news_posts;
create trigger news_posts_guard_write
    before insert or update on public.news_posts
    for each row execute function public.guard_news_post_write();

alter table public.news_posts enable row level security;

drop policy if exists news_posts_select on public.news_posts;
create policy news_posts_select on public.news_posts
    for select to authenticated
    using (
        status = 'published'
        or user_id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
    );

drop policy if exists news_posts_insert on public.news_posts;
create policy news_posts_insert on public.news_posts
    for insert to authenticated
    with check (user_id = (select auth.uid()));

drop policy if exists news_posts_update on public.news_posts;
create policy news_posts_update on public.news_posts
    for update to authenticated
    using (
        (select private.current_user_role()) = 'pemda'
        or user_id = (select auth.uid())
    )
    with check (
        (select private.current_user_role()) = 'pemda'
        or user_id = (select auth.uid())
    );

drop policy if exists news_posts_delete on public.news_posts;
create policy news_posts_delete on public.news_posts
    for delete to authenticated
    using (
        (select private.current_user_role()) = 'pemda'
        or (user_id = (select auth.uid()) and status = 'pending')
    );

grant select, insert, update, delete on public.news_posts to authenticated;

-- Storage bucket: news-images (public read; path = <user_id>/<filename>)
insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
values (
    'news-images',
    'news-images',
    true,
    5242880,
    array['image/jpeg','image/png','image/webp']
)
on conflict (id) do update set
    public = excluded.public,
    file_size_limit = excluded.file_size_limit,
    allowed_mime_types = excluded.allowed_mime_types;

do $$
begin
    create policy news_images_public_read on storage.objects
        for select to public
        using (bucket_id = 'news-images');
exception
    when duplicate_object then null;
end $$;

do $$
begin
    create policy news_images_insert on storage.objects
        for insert to authenticated
        with check (
            bucket_id = 'news-images'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
            )
        );
exception
    when duplicate_object then null;
end $$;

do $$
begin
    create policy news_images_update on storage.objects
        for update to authenticated
        using (
            bucket_id = 'news-images'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
            )
        )
        with check (
            bucket_id = 'news-images'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
            )
        );
exception
    when duplicate_object then null;
end $$;

do $$
begin
    create policy news_images_delete on storage.objects
        for delete to authenticated
        using (
            bucket_id = 'news-images'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
            )
        );
exception
    when duplicate_object then null;
end $$;
