# Glossary

Istilah domain dari Laravel, artinya, serta nama simbolnya di Rust (`situba-core` dan `situba`). Selalu tambahkan istilah baru ke daftar ini setiap kali fitur baru dibuat.

| Indonesian / Laravel | Meaning | Rust name |
| --- | --- | --- |
| Pengguna / `users` | Akun pengguna yang dapat masuk | `Profile` (`id` = Supabase `auth.users.id`) |
| Peran / `role` | Level akses | `Role` enum: `Pemda`, `Puskesmas`, `Kelurahan`, `Kader` |
| Kader | Relawan kesehatan lapangan; pemilik data skrining | `Role::Kader`, `Profile::is_kader()` |
| Puskesmas | Fasilitas kesehatan pembina wilayah | `Role::Puskesmas`; `Profile.supervisor_id` pada kader/kelurahan |
| Kelurahan | Perangkat kelurahan mitra; menaungi kader | `Role::Kelurahan`; `Profile.kelurahan_user_id` pada kader |
| Pemda | Pemerintah daerah; mengawasi seluruh wilayah & pengguna | `Role::Pemda` |
| Skrining / `patient_screenings` | Satu catatan skrining TBC pasien | `Screening`, `ScreeningInput` |
| Pasien | Warga yang diskrining | `Screening.patient_name` dkk. |
| Suspek TBC | Minimal satu jawaban `gejala_*` bernilai `"ya"` | `screening::is_suspect(&Screening) -> bool` |
| Faktor risiko | 10 pertanyaan risiko (`riwayat_kontak_tbc` … `wilayah_miskin`) | `screening::RISK_QUESTIONS` |
| Gejala | 5 pertanyaan gejala (`gejala_batuk` … `gejala_kelenjar`) | `screening::SYMPTOM_QUESTIONS` |
| Jawaban / `answers` | Peta kunci pertanyaan → `"ya"` / `"tidak"` | `Answers = BTreeMap<String, String>` |
| WNI | Kewarganegaraan Indonesia; menentukan aturan NIK | `Screening.patient_is_wni` |
| NIK | Nomor Induk Kependudukan (16 digit) | `Profile.nik`, `Screening.patient_nik` |
| RT / RW | Kode Rukun Tetangga / Rukun Warga | `Profile.rt_code` / `rw_code`, `Screening.patient_address_rt` / `_rw` |
| Materi | Materi edukasi: PDF unduhan & halaman flipbook | `Material`, `MaterialInput`, `BUCKET_MATERIALS` |
| Mitra | Informasi Puskesmas induk / Kelurahan mitra | `MitraInfo` (`app/src/ui/info.rs`) |
| Kemitraan Wilayah | Alur pengajuan/persetujuan pembinaan Kelurahan ↔ Puskesmas | `Profile.pending_supervisor_id`, `PartnershipList`, `PartnershipEdit`, `partnerships.rs` |
| Puskesmas Mitra (Kelurahan) | Layar Kelurahan memilih/mengajukan/melepaskan Puskesmas | `KelurahanPuskesmasMitra` (`app/src/ui/partnerships.rs`) |
| Kelurahan Binaan (Puskesmas) | Daftar & detail statistik RW/RT kelurahan mitra Puskesmas | `KelurahanBinaanList`, `KelurahanBinaanDetail` (`management.rs`) |
| Verifikasi Pengguna (Pemda) | Manajemen status aktif massal & edit lengkap pengguna | `UserManagement`, `UserDetail`, `bulk_set_profiles_active` |
| Detail & Ekspor Kader | Detail profil/skrining kader + ekspor `.xlsx` data kader | `KaderDetail`, `export::export_kaders_workbook(&[Profile])` |
| Ekspor Excel Skrining | Unduhan `.xlsx` data skrining pasien di klien | `export::export_workbook`, `export::export_workbook_with_kaders` |
| Berita & Testimoni | Artikel kegiatan & testimoni dengan moderasi publikasi | `NewsPost`, `NewsInput`, `BUCKET_NEWS_IMAGES`, `app/src/ui/news.rs` |
| Registrasi Mandiri | Pendaftaran akun baru (`is_active = false`) dengan pilihan pembina | `RegisterInput`, `RegistrationOption`, `registration_options()`, `register.rs` |
| Channel Update | Pilihan jalur rilis aplikasi (`stable` resmi / `beta` pratinjau) | `UpdateChannel` (`Stable`, `Beta`), `CHANNEL_BETA_TAG` (`channel-beta`) |
| Manifest Rilis | Metadata versi terbaru, changelog, dan daftar artefak + SHA-256 per platform | `UpdateManifest`, `UpdateArtifact`, `UpdateInfo` (`situba_core::updater`) |
| Popup Wajib Update | Modal pemblokir saat versi baru tersedia dengan unduhan & pasang in-app | `MandatoryUpdateModal` (`app/src/ui/update_modal.rs`), `apply_downloaded_update` |
| SweetAlert CRUD | Modal notifikasi hasil tambah/edit/hapus & dialog konfirmasi hapus tanpa CDN | `SwalAlertModal`, `SwalConfirmModal`, `classify_notice` (`app/src/ui/swal.rs`) |
| Pull-to-Refresh | Tarik layar ke bawah pada tampilan daftar/detail mobile untuk muat ulang data | `app/assets/situba-ptr.js`, `refresh_nonce` (`app/src/ui/shell.rs`) |

## Screening answer keys

Risk (`RISK_QUESTIONS`):

`riwayat_kontak_tbc`, `sakit_tbc`, `kekurangan_gizi`, `merokok`, `perokok_pasif`,
`kencing_manis`, `hiv`, `lansia`, `warga_binaan`, `wilayah_miskin`.

Symptoms (`SYMPTOM_QUESTIONS`, prefix `gejala_`):

`gejala_batuk`, `gejala_bb_turun`, `gejala_demam_hilang_timbul`,
`gejala_berkeringat_malam`, `gejala_kelenjar`.
