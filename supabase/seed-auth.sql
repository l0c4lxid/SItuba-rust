-- Demo accounts for the SITUBA Kader app.
--
-- Run BEFORE seed.sql. Every account has the password `password123`.
-- Sign in with the local Indonesian form: 081200000003, etc.
--
-- This file writes to the `auth` schema directly, which is what Supabase's own
-- documentation allows for controlled seeding. In production, create accounts with the
-- Admin API instead and never ship this file.
--
--    Password : password123
--    Pemda     : 081200000001  (+6281200000001)
--    Puskesmas : 081200000002  (+6281200000002)
--    Kelurahan : 081200000003  (+6281200000003)
--    Kader 1   : 081200000004  (+6281200000004)
--    Kader 2   : 081200000005  (+6281200000005)

create extension if not exists pgcrypto;

do $$
declare
    accounts constant jsonb := '[
        {"id":"11111111-1111-4111-8111-111111111111","phone":"+6281200000001","name":"Admin Pemda Surakarta"},
        {"id":"22222222-2222-4222-8222-222222222222","phone":"+6281200000002","name":"Puskesmas Nusukan"},
        {"id":"33333333-3333-4333-8333-333333333333","phone":"+6281200000003","name":"Kelurahan Nusukan"},
        {"id":"44444444-4444-4444-8444-444444444444","phone":"+6281200000004","name":"Kader RW 001 - 1"},
        {"id":"55555555-5555-4555-8555-555555555555","phone":"+6281200000005","name":"Kader RW 001 - 2"}
    ]'::jsonb;
    account jsonb;
    uid uuid;
    phone text;
    display_name text;
begin
    for account in select * from jsonb_array_elements(accounts) loop
        uid := (account ->> 'id')::uuid;
        phone := account ->> 'phone';
        display_name := account ->> 'name';

        insert into auth.users (
            instance_id, id, aud, role, phone, phone_confirmed_at,
            encrypted_password, raw_app_meta_data, raw_user_meta_data,
            created_at, updated_at, confirmation_token, recovery_token,
            email_change_token_new, email_change
        )
        values (
            '00000000-0000-0000-0000-000000000000', uid, 'authenticated', 'authenticated',
            phone, now(),
            crypt('password123', gen_salt('bf')),
            jsonb_build_object('provider', 'phone', 'providers', jsonb_build_array('phone')),
            jsonb_build_object('name', display_name),
            now(), now(), '', '', '', ''
        )
        on conflict (id) do update
            set phone = excluded.phone,
                encrypted_password = excluded.encrypted_password,
                phone_confirmed_at = excluded.phone_confirmed_at,
                raw_user_meta_data = excluded.raw_user_meta_data,
                updated_at = now();

        insert into auth.identities (
            provider_id, user_id, identity_data, provider,
            last_sign_in_at, created_at, updated_at
        )
        values (
            phone, uid,
            jsonb_build_object('sub', uid, 'phone', phone, 'phone_verified', true),
            'phone', now(), now(), now()
        )
        on conflict (provider_id, provider) do update
            set user_id = excluded.user_id,
                identity_data = excluded.identity_data,
                updated_at = now();
    end loop;
end $$;
