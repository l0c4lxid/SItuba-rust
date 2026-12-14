-- Wave 3 / Storage & media support:
-- - Add avatar_path to profiles, photo_path to patient_screenings, storage_path to materials
-- - Allow authenticated users to update their own avatar_path (guarded by trigger)
-- - Allow Pemda to insert/update/delete rows in public.materials
-- - Configure Storage buckets (materials, screening-photos, avatars) and RLS policies

alter table public.profiles add column if not exists avatar_path text;
alter table public.patient_screenings add column if not exists photo_path text;
alter table public.materials add column if not exists storage_path text;

update public.materials
set storage_path = 'lembar-balik.pdf'
where id = '66666666-6666-4666-8666-666666666666'
  and storage_path is null;

-- Allow authenticated users to update avatar_path (own row or pemda via policy + trigger)
grant update (avatar_path) on public.profiles to authenticated;

-- Update guard_profile_update so supervisors (puskesmas/kelurahan) still cannot alter avatar_path on kaders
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
begin
    if caller_id is null or jwt_role = 'service_role' then
        return new;
    end if;

    if caller_id = new.id then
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
        return new;
    end if;

    if caller_role = 'pemda' then
        if new.role is distinct from old.role or new.phone is distinct from old.phone then
            raise exception 'Peran dan nomor HP tidak dapat diubah dari aplikasi.'
                using errcode = '42501';
        end if;
        return new;
    end if;

    if caller_role in ('puskesmas', 'kelurahan')
        and old.role = 'kader'
        and (
            (caller_role = 'puskesmas' and old.supervisor_id = caller_id)
            or (caller_role = 'kelurahan' and old.kelurahan_user_id = caller_id)
        ) then
        if new.name is distinct from old.name
            or new.phone is distinct from old.phone
            or new.role is distinct from old.role
            or new.nik is distinct from old.nik
            or new.address is distinct from old.address
            or new.organization is distinct from old.organization
            or new.notes is distinct from old.notes
            or new.family_card_number is distinct from old.family_card_number
            or new.supervisor_id is distinct from old.supervisor_id
            or new.kelurahan_user_id is distinct from old.kelurahan_user_id
            or new.rw_code is distinct from old.rw_code
            or new.rt_code is distinct from old.rt_code
            or new.avatar_path is distinct from old.avatar_path then
            raise exception 'Anda hanya dapat mengubah status aktif kader binaan.'
                using errcode = '42501';
        end if;
        return new;
    end if;

    raise exception 'Anda tidak memiliki izin untuk mengubah profil ini.'
        using errcode = '42501';
end;
$$;

-- Materials CRUD policies for Pemda
grant insert, update, delete on public.materials to authenticated;

do $$
begin
    create policy materials_insert_pemda on public.materials
        for insert to authenticated
        with check ((select private.current_user_role()) = 'pemda');
exception
    when duplicate_object then null;
end $$;

do $$
begin
    create policy materials_update_pemda on public.materials
        for update to authenticated
        using ((select private.current_user_role()) = 'pemda')
        with check ((select private.current_user_role()) = 'pemda');
exception
    when duplicate_object then null;
end $$;

do $$
begin
    create policy materials_delete_pemda on public.materials
        for delete to authenticated
        using ((select private.current_user_role()) = 'pemda');
exception
    when duplicate_object then null;
end $$;

-- Storage buckets
insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
values
    ('materials', 'materials', true, 52428800, array['application/pdf','image/png','image/jpeg','image/webp']),
    ('screening-photos', 'screening-photos', false, 10485760, array['image/jpeg','image/png','image/webp']),
    ('avatars', 'avatars', true, 5242880, array['image/jpeg','image/png','image/webp'])
on conflict (id) do update set
    public = excluded.public,
    file_size_limit = excluded.file_size_limit,
    allowed_mime_types = excluded.allowed_mime_types;

-- Storage RLS: materials (keep existing "materials public read")
do $$
begin
    create policy materials_pemda_insert on storage.objects
        for insert to authenticated
        with check (
            bucket_id = 'materials'
            and (select private.current_user_role()) = 'pemda'
        );
exception
    when duplicate_object then null;
end $$;

do $$
begin
    create policy materials_pemda_update on storage.objects
        for update to authenticated
        using (
            bucket_id = 'materials'
            and (select private.current_user_role()) = 'pemda'
        )
        with check (
            bucket_id = 'materials'
            and (select private.current_user_role()) = 'pemda'
        );
exception
    when duplicate_object then null;
end $$;

do $$
begin
    create policy materials_pemda_delete on storage.objects
        for delete to authenticated
        using (
            bucket_id = 'materials'
            and (select private.current_user_role()) = 'pemda'
        );
exception
    when duplicate_object then null;
end $$;

-- Storage RLS: screening-photos (private; path = <kader_id>/<filename>)
do $$
begin
    create policy screening_photos_select on storage.objects
        for select to authenticated
        using (
            bucket_id = 'screening-photos'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
                or (
                    (select private.current_user_role()) = 'puskesmas'
                    and exists (
                        select 1 from public.profiles k
                        where k.id::text = (storage.foldername(name))[1]
                          and k.supervisor_id = (select auth.uid())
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
exception
    when duplicate_object then null;
end $$;

do $$
begin
    create policy screening_photos_insert on storage.objects
        for insert to authenticated
        with check (
            bucket_id = 'screening-photos'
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
    create policy screening_photos_update on storage.objects
        for update to authenticated
        using (
            bucket_id = 'screening-photos'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
            )
        )
        with check (
            bucket_id = 'screening-photos'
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
    create policy screening_photos_delete on storage.objects
        for delete to authenticated
        using (
            bucket_id = 'screening-photos'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
            )
        );
exception
    when duplicate_object then null;
end $$;

-- Storage RLS: avatars (public bucket; path = <user_id>/<filename>)
do $$
begin
    create policy avatars_owner_select on storage.objects
        for select to authenticated
        using (
            bucket_id = 'avatars'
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
    create policy avatars_owner_insert on storage.objects
        for insert to authenticated
        with check (
            bucket_id = 'avatars'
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
    create policy avatars_owner_update on storage.objects
        for update to authenticated
        using (
            bucket_id = 'avatars'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
            )
        )
        with check (
            bucket_id = 'avatars'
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
    create policy avatars_owner_delete on storage.objects
        for delete to authenticated
        using (
            bucket_id = 'avatars'
            and (
                (storage.foldername(name))[1] = (select auth.uid())::text
                or (select private.current_user_role()) = 'pemda'
            )
        );
exception
    when duplicate_object then null;
end $$;
