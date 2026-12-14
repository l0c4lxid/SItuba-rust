//! The screening questionnaire and the derived status rule.
//!
//! The questionnaire is a compatibility contract: same keys, same labels, same order as
//! `Kader\ScreeningController::questionSets()`.

use crate::models::{Answers, Screening};

/// `(key, label)` for the 10 risk questions, in form order.
pub const RISK_QUESTIONS: &[(&str, &str)] = &[
    ("riwayat_kontak_tbc", "Apakah pernah kontak erat dengan pasien TBC?"),
    ("sakit_tbc", "Apakah pernah didiagnosis TBC sebelumnya?"),
    ("kekurangan_gizi", "Apakah pernah mengalami kekurangan gizi?"),
    ("merokok", "Apakah saat ini merokok?"),
    ("perokok_pasif", "Apakah sering terpapar asap rokok (perokok pasif)?"),
    ("kencing_manis", "Apakah memiliki riwayat diabetes/kencing manis?"),
    ("hiv", "Apakah memiliki riwayat HIV?"),
    ("lansia", "Apakah berusia lebih dari 65 tahun (lansia)?"),
    ("warga_binaan", "Apakah termasuk warga binaan?"),
    ("wilayah_miskin", "Apakah tinggal di wilayah miskin atau rentan?"),
];

/// `(key, label)` for the 5 symptom questions, in form order.
pub const SYMPTOM_QUESTIONS: &[(&str, &str)] = &[
    ("gejala_batuk", "Apakah saat ini mengalami batuk?"),
    ("gejala_bb_turun", "Apakah mengalami penurunan berat badan tanpa sebab jelas?"),
    ("gejala_demam_hilang_timbul", "Apakah mengalami demam yang hilang timbul?"),
    ("gejala_berkeringat_malam", "Apakah berkeringat pada malam hari?"),
    ("gejala_kelenjar", "Apakah ada pembesaran kelenjar getah bening?"),
];

/// Labels used by the Excel export, in export order.
pub const EXPORT_LABELS: &[(&str, &str)] = &[
    ("riwayat_kontak_tbc", "Riwayat Kontak TBC"),
    ("sakit_tbc", "Pernah Diagnosis TBC"),
    ("kekurangan_gizi", "Kekurangan Gizi"),
    ("merokok", "Merokok"),
    ("perokok_pasif", "Perokok Pasif"),
    ("kencing_manis", "Kencing Manis"),
    ("hiv", "HIV"),
    ("lansia", "Lansia (>65 Tahun)"),
    ("warga_binaan", "Warga Binaan"),
    ("wilayah_miskin", "Wilayah Miskin/Rentan"),
    ("gejala_batuk", "Gejala - Batuk"),
    ("gejala_bb_turun", "Gejala - BB Turun"),
    ("gejala_demam_hilang_timbul", "Gejala - Demam Hilang Timbul"),
    ("gejala_berkeringat_malam", "Gejala - Berkeringat Malam"),
    ("gejala_kelenjar", "Gejala - Pembesaran Kelenjar"),
];

/// Number of symptom answers equal to "ya". This is the "Total Gejala" export column.
pub fn symptom_count(answers: &Answers) -> usize {
    answers
        .iter()
        .filter(|(key, value)| key.starts_with("gejala_") && value.as_str() == "ya")
        .count()
}

/// A screening is `Suspek TBC` when at least one symptom answer is "ya".
pub fn is_suspect(screening: &Screening) -> bool {
    symptom_count(&screening.answers) > 0
}

pub fn is_suspect_answers(answers: &Answers) -> bool {
    symptom_count(answers) > 0
}

/// Number of unique patients across screenings, matching Laravel's `DashboardController`:
/// deduplicate by NIK first, then phone number, then normalized `name|address`.
pub fn unique_patient_count(rows: &[Screening]) -> usize {
    use std::collections::HashSet;

    rows.iter()
        .map(|s| {
            if let Some(nik) = s.patient_nik.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
                return format!("nik:{nik}");
            }
            if let Some(phone) = s.patient_phone.as_deref().map(str::trim).filter(|v| !v.is_empty())
            {
                return format!("phone:{phone}");
            }
            let name = s.patient_name.trim().to_lowercase();
            let addr = s
                .patient_address_domisili
                .as_deref()
                .unwrap_or(s.patient_address.as_str())
                .trim()
                .to_lowercase();
            format!("name:{name}|addr:{addr}")
        })
        .collect::<HashSet<_>>()
        .len()
}

/// Display label for one answer, matching the export: "Ya" / "Tidak" / "-".
pub fn answer_label<'a>(answers: &'a Answers, key: &str) -> &'a str {
    match answers.get(key).map(String::as_str) {
        Some("ya") => "Ya",
        Some("tidak") => "Tidak",
        Some(other) => other,
        None => "-",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_symptoms_is_not_suspect() {
        let mut answers = Answers::new();
        answers.insert("riwayat_kontak_tbc".into(), "ya".into());
        answers.insert("gejala_batuk".into(), "tidak".into());
        assert!(!is_suspect_answers(&answers));
        assert_eq!(symptom_count(&answers), 0);
    }

    #[test]
    fn one_symptom_is_suspect() {
        let mut answers = Answers::new();
        answers.insert("gejala_kelenjar".into(), "ya".into());
        assert!(is_suspect_answers(&answers));
        assert_eq!(symptom_count(&answers), 1);
    }

    #[test]
    fn risk_answers_alone_never_count() {
        let mut answers = Answers::new();
        for (key, _) in RISK_QUESTIONS {
            answers.insert((*key).into(), "ya".into());
        }
        assert_eq!(symptom_count(&answers), 0);
        assert!(!is_suspect_answers(&answers));
    }

    #[test]
    fn unique_patient_count_prefers_nik_then_phone_then_name_addr() {
        use uuid::Uuid;

        let base = |name: &str, nik: Option<&str>, phone: Option<&str>, addr: &str| Screening {
            id: Uuid::new_v4(),
            kader_id: Uuid::new_v4(),
            patient_is_wni: true,
            patient_name: name.into(),
            patient_nik: nik.map(str::to_string),
            patient_phone: phone.map(str::to_string),
            patient_address: addr.into(),
            patient_gender: None,
            patient_birth_place: None,
            patient_birth_date: None,
            patient_age: None,
            patient_address_ktp: None,
            patient_address_domisili: None,
            patient_address_rt: None,
            patient_address_rw: None,
            patient_address_kelurahan: None,
            patient_weight: None,
            patient_height: None,
            notes: None,
            latitude: None,
            longitude: None,
            photo_path: None,
            answers: Answers::new(),
            created_at: None,
            updated_at: None,
        };

        let rows = vec![
            base("Siti", Some("3372010001"), None, "Nusukan"),
            base("Siti S.", Some("3372010001"), None, "Nusukan"), // same NIK -> 1
            base("Budi", None, Some("08120001"), "RT 01"),
            base("Budi P", None, Some("08120001"), "RT 02"), // same phone -> 1
            base("Andi", None, None, "RT 03"),
            base("andi ", None, None, "rt 03"), // same name+addr -> 1
        ];
        assert_eq!(unique_patient_count(&rows), 3);
    }
}
