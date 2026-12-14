-- Wave 2: Multi-role RLS policies (pemda, puskesmas, kelurahan, kader)
-- and initPlan-optimized (select auth.uid()) checks.

create schema if not exists private;

create or replace function private.current_user_role()
returns public.user_role
language sql
stable
security definer
set search_path = ''
as $$
    select role from public.profiles where id = (select auth.uid());
$$;

grant usage on schema private to authenticated;
grant execute on function private.current_user_role() to authenticated;

create index if not exists profiles_supervisor_idx on public.profiles (supervisor_id);
create index if not exists profiles_kelurahan_user_idx on public.profiles (kelurahan_user_id);

-- Update guard_profile_update so:
-- - service_role bypasses all checks
-- - pemda can update active status, organization, address, notes, and reporting links (never role/phone)
-- - puskesmas/kelurahan can update is_active on kaders they supervise
-- - regular users editing their own profile can only update name, address, notes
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
            or new.rt_code is distinct from old.rt_code then
            raise exception 'Anda hanya dapat mengubah status aktif kader binaan.'
                using errcode = '42501';
        end if;
        return new;
    end if;

    raise exception 'Anda tidak memiliki izin untuk mengubah profil ini.'
        using errcode = '42501';
end;
$$;

alter policy profiles_select on public.profiles
    using (
        id = (select auth.uid())
        or (is_active and role in ('puskesmas', 'kelurahan'))
        or (select private.current_user_role()) = 'pemda'
        or ((select private.current_user_role()) = 'puskesmas' and supervisor_id = (select auth.uid()))
        or ((select private.current_user_role()) = 'kelurahan' and kelurahan_user_id = (select auth.uid()))
    );

alter policy profiles_update_own on public.profiles
    using (
        id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
        or (
            (select private.current_user_role()) = 'puskesmas'
            and role = 'kader'
            and supervisor_id = (select auth.uid())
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
            and role = 'kader'
            and supervisor_id = (select auth.uid())
        )
        or (
            (select private.current_user_role()) = 'kelurahan'
            and role = 'kader'
            and kelurahan_user_id = (select auth.uid())
        )
    );

grant update (name, address, notes, is_active, organization, supervisor_id, kelurahan_user_id, rw_code, rt_code)
    on public.profiles to authenticated;

alter policy screenings_select_own on public.patient_screenings
    using (
        kader_id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
        or (
            (select private.current_user_role()) = 'puskesmas'
            and exists (
                select 1 from public.profiles k
                where k.id = patient_screenings.kader_id
                  and k.supervisor_id = (select auth.uid())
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

alter policy screenings_update_own on public.patient_screenings
    using (
        kader_id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
    )
    with check (
        kader_id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
    );

alter policy screenings_delete_own on public.patient_screenings
    using (
        kader_id = (select auth.uid())
        or (select private.current_user_role()) = 'pemda'
    );

revoke execute on function public.guard_profile_update() from public, anon, authenticated;
