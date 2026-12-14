-- Demo data for the SITUBA Kader app.
--
-- Run AFTER seed-auth.sql, because profiles reference auth.users.
-- Safe to re-run: every insert is an upsert or is guarded by an existence check.

-- --------------------------------------------------------------------------- profiles

insert into public.profiles (id, name, phone, role, is_active, organization, address, notes)
values (
    '11111111-1111-4111-8111-111111111111',
    'Admin Pemda Surakarta', '+6281200000001', 'pemda', true,
    'Pemerintah Kota Surakarta', 'Jl. Jend. Sudirman No. 2, Surakarta',
    'Akun pemda untuk pengawasan'
)
on conflict (id) do update set
    name = excluded.name, phone = excluded.phone, role = excluded.role,
    is_active = excluded.is_active, organization = excluded.organization,
    address = excluded.address, notes = excluded.notes;

insert into public.profiles (
    id, name, phone, role, is_active, organization, address, notes
)
values (
    '22222222-2222-4222-8222-222222222222',
    'Puskesmas Nusukan', '+6281200000002', 'puskesmas', true,
    'Puskesmas Nusukan', 'Jl. Nusukan Raya No. 12, Nusukan, Banjarsari',
    'Wilayah kerja Kelurahan Nusukan'
)
on conflict (id) do update set
    name = excluded.name, phone = excluded.phone, role = excluded.role,
    is_active = excluded.is_active, organization = excluded.organization,
    address = excluded.address, notes = excluded.notes;

insert into public.profiles (
    id, name, phone, role, is_active, organization, address, notes,
    supervisor_id
)
values (
    '33333333-3333-4333-8333-333333333333',
    'Kelurahan Nusukan', '+6281200000003', 'kelurahan', true,
    'Kelurahan Nusukan', 'Jl. Mangga Raya, Nusukan, Banjarsari',
    'Kelurahan binaan Puskesmas Nusukan',
    '22222222-2222-4222-8222-222222222222'
)
on conflict (id) do update set
    name = excluded.name, phone = excluded.phone, role = excluded.role,
    is_active = excluded.is_active, organization = excluded.organization,
    address = excluded.address, notes = excluded.notes,
    supervisor_id = excluded.supervisor_id;

insert into public.profiles (
    id, name, phone, role, is_active, organization, address, notes,
    supervisor_id, kelurahan_user_id, rw_code, rt_code
)
values (
    '44444444-4444-4444-8444-444444444444',
    'Kader RW 001 - 1', '+6281200000004', 'kader', true,
    'Puskesmas Nusukan', 'Kelurahan Nusukan RW 001, Banjarsari',
    'Kader wilayah RW 001',
    '22222222-2222-4222-8222-222222222222',
    '33333333-3333-4333-8333-333333333333',
    '001', '001'
)
on conflict (id) do update set
    name = excluded.name, phone = excluded.phone, role = excluded.role,
    is_active = excluded.is_active, organization = excluded.organization,
    address = excluded.address, notes = excluded.notes,
    supervisor_id = excluded.supervisor_id,
    kelurahan_user_id = excluded.kelurahan_user_id,
    rw_code = excluded.rw_code, rt_code = excluded.rt_code;

insert into public.profiles (
    id, name, phone, role, is_active, organization, address, notes,
    supervisor_id, kelurahan_user_id, rw_code, rt_code
)
values (
    '55555555-5555-4555-8555-555555555555',
    'Kader RW 001 - 2', '+6281200000005', 'kader', true,
    'Puskesmas Nusukan', 'Kelurahan Nusukan RW 001, Banjarsari',
    'Kader wilayah RW 001',
    '22222222-2222-4222-8222-222222222222',
    '33333333-3333-4333-8333-333333333333',
    '001', '002'
)
on conflict (id) do update set
    name = excluded.name, phone = excluded.phone, role = excluded.role,
    is_active = excluded.is_active, organization = excluded.organization,
    address = excluded.address, notes = excluded.notes,
    supervisor_id = excluded.supervisor_id,
    kelurahan_user_id = excluded.kelurahan_user_id,
    rw_code = excluded.rw_code, rt_code = excluded.rt_code;

-- ------------------------------------------------------------------------- screenings

with demo (
    kader_id, patient_name, patient_nik, patient_phone, patient_gender,
    birth_place, birth_date, patient_age, rt, rw, weight, height,
    symptoms, risk_flags, days_ago
) as (
    values
    ('44444444-4444-4444-8444-444444444444', 'Siti Santoso', '3372010000000001', '081210010001', 'P', 'Surakarta', date '1968-04-12', 58, '001', '001', 58::double precision, 155::double precision, 2, true, 2),
    ('44444444-4444-4444-8444-444444444444', 'Budi Prasetyo', '3372010000000002', '081210010002', 'L', 'Boyolali', date '1990-09-03', 36, '002', '001', 71, 170, 0, false, 5),
    ('44444444-4444-4444-8444-444444444444', 'Rina Wulandari', '3372010000000003', '081210010003', 'P', 'Klaten', date '1985-01-21', 41, '003', '001', 63, 160, 1, true, 12),
    ('44444444-4444-4444-8444-444444444444', 'Agus Wijaya', '3372010000000004', '081210010004', 'L', 'Sukoharjo', date '1955-11-30', 71, '004', '001', 66, 168, 3, true, 22),
    ('44444444-4444-4444-8444-444444444444', 'Dewi Lestari', '3372010000000005', '081210010005', 'P', 'Surakarta', date '1998-06-17', 28, '005', '001', 52, 158, 0, false, 35),
    ('44444444-4444-4444-8444-444444444444', 'Rudi Hidayat', '3372010000000006', '081210010006', 'L', 'Karanganyar', date '1974-02-08', 52, '001', '001', 78, 172, 1, true, 41),
    ('55555555-5555-4555-8555-555555555555', 'Nina Saputra', '3372010000000007', '081210010007', 'P', 'Surakarta', date '1993-03-14', 33, '002', '001', 60, 162, 0, false, 3),
    ('55555555-5555-4555-8555-555555555555', 'Bagus Utami', '3372010000000008', '081210010008', 'L', 'Boyolali', date '1962-08-25', 64, '003', '001', 69, 165, 4, true, 16),
    ('55555555-5555-4555-8555-555555555555', 'Eka Santoso', '3372010000000009', '081210010009', 'P', 'Klaten', date '2001-12-01', 24, '004', '001', 55, 157, 0, false, 52),
    ('55555555-5555-4555-8555-555555555555', 'Lilis Wulandari', '3372010000000010', '081210010010', 'P', 'Sukoharjo', date '1949-05-19', 77, '005', '001', 50, 150, 5, true, 80)
)
insert into public.patient_screenings (
    kader_id, patient_is_wni, patient_name, patient_nik, patient_phone,
    patient_address, patient_gender, patient_birth_place, patient_birth_date,
    patient_age, patient_address_ktp, patient_address_domisili,
    patient_address_rt, patient_address_rw, patient_address_kelurahan,
    patient_weight, patient_height, answers, created_at
)
select
    d.kader_id,
    true,
    d.patient_name,
    d.patient_nik,
    d.patient_phone,
    format('RT %s / RW %s, Nusukan', d.rt, d.rw),
    d.patient_gender,
    d.birth_place,
    d.birth_date,
    d.patient_age,
    format('RT %s / RW %s, Nusukan, Banjarsari', d.rt, d.rw),
    format('RT %s / RW %s, Nusukan, Banjarsari', d.rt, d.rw),
    d.rt,
    d.rw,
    'Kelurahan Nusukan',
    d.weight,
    d.height,
    jsonb_build_object(
        'riwayat_kontak_tbc', case when d.risk_flags then 'ya' else 'tidak' end,
        'sakit_tbc', 'tidak',
        'kekurangan_gizi', 'tidak',
        'merokok', case when d.patient_gender = 'L' and d.risk_flags then 'ya' else 'tidak' end,
        'perokok_pasif', case when d.risk_flags then 'ya' else 'tidak' end,
        'kencing_manis', case when d.patient_age > 50 then 'ya' else 'tidak' end,
        'hiv', 'tidak',
        'lansia', case when d.patient_age > 65 then 'ya' else 'tidak' end,
        'warga_binaan', 'tidak',
        'wilayah_miskin', case when d.risk_flags then 'ya' else 'tidak' end,
        'gejala_batuk', case when d.symptoms >= 1 then 'ya' else 'tidak' end,
        'gejala_bb_turun', case when d.symptoms >= 2 then 'ya' else 'tidak' end,
        'gejala_demam_hilang_timbul', case when d.symptoms >= 3 then 'ya' else 'tidak' end,
        'gejala_berkeringat_malam', case when d.symptoms >= 4 then 'ya' else 'tidak' end,
        'gejala_kelenjar', case when d.symptoms >= 5 then 'ya' else 'tidak' end
    ),
    now() - make_interval(days => d.days_ago)
from demo d
where not exists (
    select 1
    from public.patient_screenings s
    where s.kader_id = d.kader_id
      and s.patient_nik = d.patient_nik
);

-- ------------------------------------------------------------------------- materials
-- Upload `public/pdf/Lembar balik.pdf` to the `materials` bucket as
-- `lembar-balik.pdf` (see supabase/README.md). The URL below is public.

insert into public.materials (id, title, description, url, kind, sort_order, storage_path)
values (
    '66666666-6666-4666-8666-666666666666',
    'Lembar Balik TBC',
    'Lembar balik untuk penyuluhan TBC bersama warga.',
    'https://ulscxfhztlbxgpbsaxdr.supabase.co/storage/v1/object/public/materials/lembar-balik.pdf',
    'download',
    10,
    'lembar-balik.pdf'
)
on conflict (id) do update set
    title = excluded.title,
    description = excluded.description,
    url = excluded.url,
    kind = excluded.kind,
    sort_order = excluded.sort_order,
    storage_path = excluded.storage_path;
