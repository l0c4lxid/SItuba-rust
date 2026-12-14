# Glossary

The original's domain terms, what they mean, and their name in Rust. Add to this as units
bring new terms; every unit must use the same name.

| Indonesian / Laravel | Meaning | Rust name |
| --- | --- | --- |
| Pengguna / `users` | A person who can sign in | `Profile` (id = Supabase auth user id) |
| Peran / `role` | Access level | `Role` enum: `Pemda`, `Puskesmas`, `Kelurahan`, `Kader` |
| Kader | Community health volunteer; owns screenings | `Role::Kader`, `Profile::is_kader()` |
| Puskesmas | Community health centre; supervises kaders | `Role::Puskesmas`; a kader's `supervisor_id` |
| Kelurahan | Village office; hosts kaders | `Role::Kelurahan`; a kader's `kelurahan_user_id` |
| Pemda | Regional government; sees everything | `Role::Pemda` |
| Skrining / `patient_screenings` | One TBC screening of one patient | `Screening` |
| Pasien | The person being screened | `Screening.patient_name` etc. |
| Suspek TBC | Any `gejala_*` answer is `ya` | `screening::is_suspect(&Screening) -> bool` |
| Faktor risiko | The 10 risk questions (`riwayat_kontak_tbc` … `wilayah_miskin`) | `screening::RISK_QUESTIONS` |
| Gejala | The 5 symptom questions (`gejala_batuk` … `gejala_kelenjar`) | `screening::SYMPTOM_QUESTIONS` |
| Jawaban / `answers` | Question key -> `"ya"` or `"tidak"` | `Answers = BTreeMap<String, Answer>` |
| WNI | Indonesian citizen; NIK is mandatory when true | `Screening.patient_is_wni` |
| NIK | Indonesian identity number | `Screening.patient_nik` |
| RT / RW | Neighbourhood / community unit codes | `Screening.patient_address_rt` / `_rw` |
| Materi | Education materials: downloads and flipbook pages | `Material` |
| Flipbook | Page-by-page viewer of a PDF converted to images | `MaterialPage` |
| Mitra | Partner institution shown with kelurahan info | `PartnerInfo` |
| Ekspor Excel | Download of all of a kader's screenings | `export::workbook(&[Screening]) -> Vec<u8>` |

## Screening answer keys

Risk (`RISK_QUESTIONS`):

`riwayat_kontak_tbc`, `sakit_tbc`, `kekurangan_gizi`, `merokok`, `perokok_pasif`,
`kencing_manis`, `hiv`, `lansia`, `warga_binaan`, `wilayah_miskin`.

Symptoms (`SYMPTOM_QUESTIONS`, prefix `gejala_`):

`gejala_batuk`, `gejala_bb_turun`, `gejala_demam_hilang_timbul`,
`gejala_berkeringat_malam`, `gejala_kelenjar`.
