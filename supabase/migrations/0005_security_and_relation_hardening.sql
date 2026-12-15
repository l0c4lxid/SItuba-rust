-- Security & user-relation hardening:
-- 1. Enforce caller is_active = true across RLS policies & write triggers (keeping self-read on profiles_select).
-- 2. Lock patient_screenings INSERT policy to role = 'kader'.
-- 3. Cascade kelurahan.supervisor_id changes to all its kaders, backfill out-of-sync rows,
--    and tighten Puskesmas scope to match Laravel (kelurahan-authoritative when linked).
-- 4. Harden handle_new_user_registration() against spoofed supervisor/kelurahan IDs.

-- ------------------------------------------------------------------ 1. Private SECURITY DEFINER helpers

create or replace function private.current_user_is_active()
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
    select coalesce((select is_active from public.profiles where id = (select auth.uid())), false);
$$;

grant execute on function private.current_user_is_active() to authenticated;

create or replace function private.is_puskesmas_kader(kader_sup_id uuid, kader_kel_id uuid, pusk_id uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
    select case
        when kader_kel_id is not null then
            private.is_puskesmas_kelurahan(kader_kel_id, pusk_id)
        else
            kader_sup_id = pusk_id
    end;
$$;

grant execute on function private.is_puskesmas_kader(uuid, uuid, uuid) to authenticated;

-- ------------------------------------------------------------------ 2. Backfill out-of-sync kader.supervisor_id

update public.profiles k
set supervisor_id = kel.supervisor_id
from public.profiles kel
where k.role = 'kader'
  and k.kelurahan_user_id = kel.id
  and kel.role = 'kelurahan'
  and k.supervisor_id is distinct from kel.supervisor_id;

-- ------------------------------------------------------------------ 3. Guard & cascade triggers on public.profiles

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

    -- Allow internal supervisor_id cascade only from sync_kelurahan_kaders_supervisor().
    if pg_trigger_depth() > 1
        and current_setting('situba.internal_sync', true) = 'on'
        and old.role = 'kader'
        and new.name is not distinct from old.name
        and new.phone is not distinct from old.phone
        and new.role is not distinct from old.role
        and new.is_active is not distinct from old.is_active
        and new.nik is not distinct from old.nik
        and new.address is not distinct from old.address
        and new.organization is not distinct from old.organization
        and new.notes is not distinct from old.notes
        and new.family_card_number is not distinct from old.family_card_number
        and new.pending_supervisor_id is not distinct from old.pending_supervisor_id
        and new.kelurahan_user_id is not distinct from old.kelurahan_user_id
        and new.rw_code is not distinct from old.rw_code
        and new.rt_code is not distinct from old.rt_code
        and new.avatar_path is not distinct from old.avatar_path then
        return new;
    end if;

    if not private.current_user_is_active() then
        raise exception 'Akun Anda belum aktif atau telah dinonaktifkan.'
            using errcode = '42501';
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

        if new.role = 'kelurahan'
            and new.supervisor_id is not null
            and new.pending_supervisor_id = new.supervisor_id then
            new.pending_supervisor_id := null;
        end if;

        if new.role = 'kader'
            and new.kelurahan_user_id is distinct from old.kelurahan_user_id
            and new.supervisor_id is not distinct from old.supervisor_id then
            new.supervisor_id := case
                when new.kelurahan_user_id is not null then private.user_supervisor_id(new.kelurahan_user_id)
                else null
            end;
        end if;

        return new;
    end if;

    -- Puskesmas managing Kadernya or Kelurahan Binaan / Pending Request
    if caller_role = 'puskesmas' then
        if old.role = 'kader'
            and private.is_puskesmas_kader(old.supervisor_id, old.kelurahan_user_id, caller_id) then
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

create or replace function public.sync_kelurahan_kaders_supervisor()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
    if new.role = 'kelurahan' and new.supervisor_id is distinct from old.supervisor_id then
        perform set_config('situba.internal_sync', 'on', true);
        update public.profiles
        set supervisor_id = new.supervisor_id
        where role = 'kader'
          and kelurahan_user_id = new.id
          and supervisor_id is distinct from new.supervisor_id;
        perform set_config('situba.internal_sync', 'off', true);
    end if;
    return new;
end;
$$;

revoke execute on function public.sync_kelurahan_kaders_supervisor() from public, anon, authenticated;

drop trigger if exists profiles_sync_kelurahan_kaders on public.profiles;
create trigger profiles_sync_kelurahan_kaders
    after update of supervisor_id on public.profiles
    for each row
    when (old.role = 'kelurahan' and old.supervisor_id is distinct from new.supervisor_id)
    execute function public.sync_kelurahan_kaders_supervisor();

-- ------------------------------------------------------------------ 4. Harden handle_new_user_registration()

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

    if target_role = 'puskesmas' then
        kel_id := null;
        sup_id := null;
    elsif target_role = 'kelurahan' then
        kel_id := null;
        if sup_id is not null and not exists (
            select 1
            from public.profiles p
            where p.id = sup_id
              and p.role = 'puskesmas'
              and p.is_active = true
        ) then
            raise exception 'Puskesmas pembina yang dipilih tidak valid atau belum aktif.'
                using errcode = '22023';
        end if;
    elsif target_role = 'kader' then
        if kel_id is null or not exists (
            select 1
            from public.profiles p
            where p.id = kel_id
              and p.role = 'kelurahan'
              and p.is_active = true
        ) then
            raise exception 'Kelurahan mitra yang dipilih tidak valid atau belum aktif.'
                using errcode = '22023';
        end if;

        -- Always derive Puskesmas from the selected Kelurahan; ignore client-supplied supervisor_id.
        select p.supervisor_id into sup_id
        from public.profiles p
        where p.id = kel_id
          and p.role = 'kelurahan';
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

-- ------------------------------------------------------------------ 5. Harden guard_news_post_write()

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

    if not private.current_user_is_active() then
        raise exception 'Akun Anda belum aktif atau telah dinonaktifkan.'
            using errcode = '42501';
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

revoke execute on function public.guard_news_post_write() from public, anon, authenticated;

-- ------------------------------------------------------------------ 6. Tighten all authenticated RLS policies

-- public.profiles (keep self-read unconditional so inactive logins receive a clear error message)
alter policy profiles_select on public.profiles
    using (
        id = (select auth.uid())
        or (
            (select private.current_user_is_active())
            and (
                (is_active and role in ('puskesmas', 'kelurahan'))
                or (select private.current_user_role()) = 'pemda'
                or (
                    (select private.current_user_role()) = 'puskesmas'
                    and (
                        (role = 'kelurahan' and (supervisor_id = (select auth.uid()) or pending_supervisor_id = (select auth.uid())))
                        or (role = 'kader' and private.is_puskesmas_kader(supervisor_id, kelurahan_user_id, (select auth.uid())))
                    )
                )
                or (
                    (select private.current_user_role()) = 'kelurahan'
                    and kelurahan_user_id = (select auth.uid())
                )
            )
        )
    );

alter policy profiles_update_own on public.profiles
    using (
        (select private.current_user_is_active())
        and (
            id = (select auth.uid())
            or (select private.current_user_role()) = 'pemda'
            or (
                (select private.current_user_role()) = 'puskesmas'
                and (
                    (role = 'kader' and private.is_puskesmas_kader(supervisor_id, kelurahan_user_id, (select auth.uid())))
                    or (role = 'kelurahan' and (supervisor_id = (select auth.uid()) or pending_supervisor_id = (select auth.uid())))
                )
            )
            or (
                (select private.current_user_role()) = 'kelurahan'
                and role = 'kader'
                and kelurahan_user_id = (select auth.uid())
            )
        )
    )
    with check (
        (select private.current_user_is_active())
        and (
            id = (select auth.uid())
            or (select private.current_user_role()) = 'pemda'
            or (
                (select private.current_user_role()) = 'puskesmas'
                and (
                    (role = 'kader' and private.is_puskesmas_kader(supervisor_id, kelurahan_user_id, (select auth.uid())))
                    or (role = 'kelurahan' and (supervisor_id = (select auth.uid()) or pending_supervisor_id = (select auth.uid()) or (supervisor_id is null and pending_supervisor_id is null)))
                )
            )
            or (
                (select private.current_user_role()) = 'kelurahan'
                and role = 'kader'
                and kelurahan_user_id = (select auth.uid())
            )
        )
    );

-- public.patient_screenings
alter policy screenings_select_own on public.patient_screenings
    using (
        (select private.current_user_is_active())
        and (
            kader_id = (select auth.uid())
            or (select private.current_user_role()) = 'pemda'
            or (
                (select private.current_user_role()) = 'puskesmas'
                and exists (
                    select 1 from public.profiles k
                    where k.id = patient_screenings.kader_id
                      and private.is_puskesmas_kader(k.supervisor_id, k.kelurahan_user_id, (select auth.uid()))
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
        )
    );

alter policy screenings_insert_own on public.patient_screenings
    with check (
        (select private.current_user_is_active())
        and (select private.current_user_role()) = 'kader'
        and kader_id = (select auth.uid())
    );

alter policy screenings_update_own on public.patient_screenings
    using (
        (select private.current_user_is_active())
        and (
            kader_id = (select auth.uid())
            or (select private.current_user_role()) = 'pemda'
        )
    )
    with check (
        (select private.current_user_is_active())
        and (
            kader_id = (select auth.uid())
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy screenings_delete_own on public.patient_screenings
    using (
        (select private.current_user_is_active())
        and (
            kader_id = (select auth.uid())
            or (select private.current_user_role()) = 'pemda'
        )
    );

-- public.materials
alter policy materials_select on public.materials
    using ((select private.current_user_is_active()));

alter policy materials_insert_pemda on public.materials
    with check (
        (select private.current_user_is_active())
        and (select private.current_user_role()) = 'pemda'
    );

alter policy materials_update_pemda on public.materials
    using (
        (select private.current_user_is_active())
        and (select private.current_user_role()) = 'pemda'
    )
    with check (
        (select private.current_user_is_active())
        and (select private.current_user_role()) = 'pemda'
    );

alter policy materials_delete_pemda on public.materials
    using (
        (select private.current_user_is_active())
        and (select private.current_user_role()) = 'pemda'
    );

-- public.news_posts
alter policy news_posts_select on public.news_posts
    using (
        (select private.current_user_is_active())
        and (
            status = 'published'
            or user_id = (select auth.uid())
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy news_posts_insert on public.news_posts
    with check (
        (select private.current_user_is_active())
        and user_id = (select auth.uid())
    );

alter policy news_posts_update on public.news_posts
    using (
        (select private.current_user_is_active())
        and (
            (select private.current_user_role()) = 'pemda'
            or user_id = (select auth.uid())
        )
    )
    with check (
        (select private.current_user_is_active())
        and (
            (select private.current_user_role()) = 'pemda'
            or user_id = (select auth.uid())
        )
    );

alter policy news_posts_delete on public.news_posts
    using (
        (select private.current_user_is_active())
        and (
            (select private.current_user_role()) = 'pemda'
            or (user_id = (select auth.uid()) and status = 'pending')
        )
    );

-- storage.objects (authenticated policies only; public read policies stay public)
alter policy materials_pemda_insert on storage.objects
    with check (
        bucket_id = 'materials'
        and (select private.current_user_is_active())
        and (select private.current_user_role()) = 'pemda'
    );

alter policy materials_pemda_update on storage.objects
    using (
        bucket_id = 'materials'
        and (select private.current_user_is_active())
        and (select private.current_user_role()) = 'pemda'
    )
    with check (
        bucket_id = 'materials'
        and (select private.current_user_is_active())
        and (select private.current_user_role()) = 'pemda'
    );

alter policy materials_pemda_delete on storage.objects
    using (
        bucket_id = 'materials'
        and (select private.current_user_is_active())
        and (select private.current_user_role()) = 'pemda'
    );

alter policy screening_photos_select on storage.objects
    using (
        bucket_id = 'screening-photos'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
            or (
                (select private.current_user_role()) = 'puskesmas'
                and exists (
                    select 1 from public.profiles k
                    where k.id::text = (storage.foldername(name))[1]
                      and private.is_puskesmas_kader(k.supervisor_id, k.kelurahan_user_id, (select auth.uid()))
                )
            )
            or (
                (select private.current_user_role()) = 'kelurahan'
                and exists (
                    select 1 from public.profiles k
                    where k.id::text = (storage.foldername(name))[1]
                      and k.kelurahan_user_id = (select auth.uid())
                )
            )
        )
    );

alter policy screening_photos_insert on storage.objects
    with check (
        bucket_id = 'screening-photos'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy screening_photos_update on storage.objects
    using (
        bucket_id = 'screening-photos'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    )
    with check (
        bucket_id = 'screening-photos'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy screening_photos_delete on storage.objects
    using (
        bucket_id = 'screening-photos'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy avatars_owner_select on storage.objects
    using (
        bucket_id = 'avatars'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy avatars_owner_insert on storage.objects
    with check (
        bucket_id = 'avatars'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy avatars_owner_update on storage.objects
    using (
        bucket_id = 'avatars'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    )
    with check (
        bucket_id = 'avatars'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy avatars_owner_delete on storage.objects
    using (
        bucket_id = 'avatars'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy news_images_insert on storage.objects
    with check (
        bucket_id = 'news-images'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy news_images_update on storage.objects
    using (
        bucket_id = 'news-images'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    )
    with check (
        bucket_id = 'news-images'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );

alter policy news_images_delete on storage.objects
    using (
        bucket_id = 'news-images'
        and (select private.current_user_is_active())
        and (
            (storage.foldername(name))[1] = (select auth.uid())::text
            or (select private.current_user_role()) = 'pemda'
        )
    );
