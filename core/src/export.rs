//! XLSX export of a kader's screenings.
//!
//! Column order, labels and the "Suspek TBC" / "Total Gejala" derived columns are copied
//! from `Kader\ScreeningController::exportExcel`. NIK, phone, RT and RW are written as
//! text so Excel does not strip leading zeros.

use crate::auth::display_phone;
use crate::error::Result;
use crate::models::{Profile, Screening};
use crate::screening::{self, EXPORT_LABELS};
use chrono::{DateTime, Utc};
use rust_xlsxwriter::{Format, Workbook};
use std::collections::BTreeMap;
use uuid::Uuid;

enum Cell {
    Text(String),
    Number(f64),
}

pub fn export_workbook(kader_name: &str, rows: &[Screening]) -> Result<Vec<u8>> {
    export_workbook_with_kaders(kader_name, rows, &BTreeMap::new())
}

pub fn export_workbook_with_kaders(
    fallback_kader_name: &str,
    rows: &[Screening],
    kader_names: &BTreeMap<Uuid, String>,
) -> Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Skrining")?;

    let bold = Format::new().set_bold();
    let text = Format::new().set_num_format("@");

    // ---- headings
    let mut headings: Vec<String> = vec![
        "No".into(),
        "Status Skrining".into(),
        "Total Gejala".into(),
        "Nama".into(),
        "WNI".into(),
        "NIK".into(),
        "Nomor HP".into(),
        "Alamat".into(),
        "Jenis Kelamin".into(),
        "Tempat Lahir".into(),
        "Tanggal Lahir".into(),
        "Umur".into(),
        "Alamat KTP".into(),
        "Alamat Domisili".into(),
        "RT".into(),
        "RW".into(),
        "Kelurahan".into(),
        "BB (kg)".into(),
        "TB (cm)".into(),
        "Kader".into(),
        "Latitude".into(),
        "Longitude".into(),
        "Tanggal Skrining".into(),
    ];
    headings.extend(EXPORT_LABELS.iter().map(|(_, label)| (*label).to_string()));

    for (col, heading) in headings.iter().enumerate() {
        sheet.write_string_with_format(0, col as u16, heading, &bold)?;
    }

    // ---- rows
    for (index, s) in rows.iter().enumerate() {
        let row = (index + 1) as u32;
        let symptom_total = screening::symptom_count(&s.answers);
        let status = if symptom_total > 0 {
            "Suspek TBC"
        } else {
            "Tidak Suspek"
        };

        let cells: Vec<Cell> = vec![
            Cell::Number((index + 1) as f64),
            Cell::Text(status.into()),
            Cell::Number(symptom_total as f64),
            Cell::Text(text_or_dash(&s.patient_name)),
            Cell::Text(if s.patient_is_wni { "Ya" } else { "Tidak" }.into()),
            Cell::Text(text_value(s.patient_nik.as_deref())),
            Cell::Text(text_value(s.patient_phone.as_deref())),
            Cell::Text(text_or_dash(&s.patient_address)),
            Cell::Text(text_value(s.patient_gender.as_deref())),
            Cell::Text(text_value(s.patient_birth_place.as_deref())),
            Cell::Text(
                s.patient_birth_date
                    .map(|d| d.format("%d/%m/%Y").to_string())
                    .unwrap_or_else(|| "-".into()),
            ),
            match s.patient_age {
                Some(age) => Cell::Number(age as f64),
                None => Cell::Text("-".into()),
            },
            Cell::Text(text_value(s.patient_address_ktp.as_deref())),
            Cell::Text(text_value(s.patient_address_domisili.as_deref())),
            Cell::Text(text_value(s.patient_address_rt.as_deref())),
            Cell::Text(text_value(s.patient_address_rw.as_deref())),
            Cell::Text(text_value(s.patient_address_kelurahan.as_deref())),
            number_or_dash(s.patient_weight),
            number_or_dash(s.patient_height),
            Cell::Text(text_or_dash(
                kader_names
                    .get(&s.kader_id)
                    .map(String::as_str)
                    .unwrap_or(fallback_kader_name),
            )),
            number_or_dash(s.latitude),
            number_or_dash(s.longitude),
            Cell::Text(
                s.created_at
                    .map(|d| d.format("%d/%m/%Y %H:%M").to_string())
                    .unwrap_or_else(|| "-".into()),
            ),
        ];

        // Append the 15 answers in export order.
        let mut cells = cells;
        for (key, _) in EXPORT_LABELS {
            cells.push(Cell::Text(screening::answer_label(&s.answers, key).into()));
        }

        for (col, cell) in cells.into_iter().enumerate() {
            let col = col as u16;
            match cell {
                Cell::Text(value) => {
                    // Text columns: NIK (5), HP (6), RT (14), RW (15).
                    if matches!(col, 5 | 6 | 14 | 15) {
                        sheet.write_string_with_format(row, col, &value, &text)?;
                    } else {
                        sheet.write_string(row, col, &value)?;
                    }
                }
                Cell::Number(value) => {
                    sheet.write_number(row, col, value)?;
                }
            }
        }
    }

    sheet.set_column_width(3, 28)?;
    sheet.set_column_width(7, 36)?;
    sheet.set_column_width(12, 32)?;
    sheet.set_column_width(13, 32)?;
    for col in 23..(23 + EXPORT_LABELS.len() as u16) {
        sheet.set_column_width(col, 24)?;
    }
    sheet.set_freeze_panes(1, 0)?;

    Ok(workbook.save_to_buffer()?)
}

fn text_value(value: Option<&str>) -> String {
    match value.map(str::trim) {
        Some(v) if !v.is_empty() => v.to_string(),
        _ => "-".into(),
    }
}

fn text_or_dash(value: &str) -> String {
    if value.trim().is_empty() {
        "-".into()
    } else {
        value.trim().to_string()
    }
}

fn number_or_dash(value: Option<f64>) -> Cell {
    match value {
        Some(v) => Cell::Number(v),
        None => Cell::Text("-".into()),
    }
}

/// Export a list of Kader profiles to an `.xlsx` workbook matching Laravel's kader export.
pub fn export_kaders_workbook(kaders: &[Profile]) -> Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Data Kader")?;

    let bold = Format::new().set_bold();
    let text = Format::new().set_num_format("@");

    let headings = [
        "No",
        "Nama",
        "Nomor HP",
        "NIK",
        "Organisasi",
        "Wilayah",
        "Alamat",
        "Status",
        "Catatan",
    ];
    for (col, heading) in headings.iter().enumerate() {
        sheet.write_string_with_format(0, col as u16, *heading, &bold)?;
    }

    for (idx, p) in kaders.iter().enumerate() {
        let row = (idx + 1) as u32;
        sheet.write_number(row, 0, (idx + 1) as f64)?;
        sheet.write_string(row, 1, text_or_dash(&p.name))?;
        sheet.write_string_with_format(row, 2, display_phone(&p.phone), &text)?;
        sheet.write_string_with_format(row, 3, text_value(p.nik.as_deref()), &text)?;
        sheet.write_string(row, 4, text_value(p.organization.as_deref()))?;
        sheet.write_string(row, 5, p.area().unwrap_or_else(|| "-".into()))?;
        sheet.write_string(row, 6, text_value(p.address.as_deref()))?;
        sheet.write_string(row, 7, if p.is_active { "Aktif" } else { "Tidak Aktif" })?;
        sheet.write_string(row, 8, text_value(p.notes.as_deref()))?;
    }

    sheet.set_column_width(1, 26)?;
    sheet.set_column_width(2, 18)?;
    sheet.set_column_width(3, 20)?;
    sheet.set_column_width(4, 24)?;
    sheet.set_column_width(6, 32)?;
    sheet.set_freeze_panes(1, 0)?;

    Ok(workbook.save_to_buffer()?)
}

/// Kept for callers that want the export timestamp format in one place.
pub fn format_timestamp(value: Option<DateTime<Utc>>) -> String {
    value
        .map(|d| d.format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_else(|| "-".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produces_a_zip_workbook() {
        let bytes = export_workbook("Kader Uji", &[]).expect("export");
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[0..2], b"PK");
    }

    #[test]
    fn kader_export_produces_zip_workbook() {
        let kader = Profile {
            id: Uuid::new_v4(),
            name: "Kader Satu".into(),
            phone: "+6281200000004".into(),
            role: crate::models::Role::Kader,
            is_active: true,
            nik: Some("3372010000000001".into()),
            address: Some("Nusukan".into()),
            organization: Some("Puskesmas Nusukan".into()),
            notes: None,
            family_card_number: None,
            supervisor_id: None,
            pending_supervisor_id: None,
            kelurahan_user_id: None,
            rw_code: Some("001".into()),
            rt_code: Some("002".into()),
            avatar_path: None,
            created_at: None,
            updated_at: None,
        };
        let bytes = export_kaders_workbook(&[kader]).expect("kader export");
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[0..2], b"PK");
    }
}
