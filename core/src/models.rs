use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

/// Access level. Mirrors `public.user_role` in Postgres and `App\Enums\UserRole`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Pemda,
    Puskesmas,
    Kelurahan,
    Kader,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Pemda => "pemda",
            Role::Puskesmas => "puskesmas",
            Role::Kelurahan => "kelurahan",
            Role::Kader => "kader",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Role::Pemda => "Pemda",
            Role::Puskesmas => "Puskesmas",
            Role::Kelurahan => "Kelurahan",
            Role::Kader => "Kader",
        }
    }
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// `public.profiles`: one row per Supabase auth user, flattening the old
/// `users` + `user_details` pair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub phone: String,
    pub role: Role,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default)]
    pub nik: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub organization: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub family_card_number: Option<String>,
    #[serde(default)]
    pub supervisor_id: Option<Uuid>,
    #[serde(default)]
    pub kelurahan_user_id: Option<Uuid>,
    #[serde(default)]
    pub rw_code: Option<String>,
    #[serde(default)]
    pub rt_code: Option<String>,
    #[serde(default)]
    pub avatar_path: Option<String>,
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

impl Profile {
    pub fn is_kader(&self) -> bool {
        self.role == Role::Kader
    }

    /// "RW 001 / RT 002" when both codes exist.
    pub fn area(&self) -> Option<String> {
        match (
            self.rw_code.as_deref().filter(|s| !s.is_empty()),
            self.rt_code.as_deref().filter(|s| !s.is_empty()),
        ) {
            (Some(rw), Some(rt)) => Some(format!("RW {rw} / RT {rt}")),
            (Some(rw), None) => Some(format!("RW {rw}")),
            (None, Some(rt)) => Some(format!("RT {rt}")),
            (None, None) => None,
        }
    }

    /// The label used in kelurahan dropdowns: always prefixed with "Kelurahan ".
    pub fn kelurahan_label(&self) -> String {
        let raw = self
            .organization
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.name)
            .trim();
        if raw.to_lowercase().starts_with("kelurahan ") {
            raw.to_string()
        } else {
            format!("Kelurahan {}", title_case(raw))
        }
    }
}

fn default_true() -> bool {
    true
}

/// Supabase Auth session, persisted between launches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    #[serde(default)]
    pub expires_in: i64,
    /// Unix seconds. Computed when the token is received.
    #[serde(default)]
    pub expires_at: Option<i64>,
    pub user: AuthUser,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: Uuid,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}

impl Session {
    pub fn is_expired(&self) -> bool {
        match self.expires_at {
            Some(at) => Utc::now().timestamp() + 60 >= at,
            None => false,
        }
    }
}

/// Question key -> `"ya"` / `"tidak"`.
pub type Answers = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Screening {
    pub id: Uuid,
    pub kader_id: Uuid,
    #[serde(default = "default_true")]
    pub patient_is_wni: bool,
    pub patient_name: String,
    #[serde(default)]
    pub patient_nik: Option<String>,
    #[serde(default)]
    pub patient_phone: Option<String>,
    #[serde(default)]
    pub patient_address: String,
    #[serde(default)]
    pub patient_gender: Option<String>,
    #[serde(default)]
    pub patient_birth_place: Option<String>,
    #[serde(default)]
    pub patient_birth_date: Option<NaiveDate>,
    #[serde(default)]
    pub patient_age: Option<i32>,
    #[serde(default)]
    pub patient_address_ktp: Option<String>,
    #[serde(default)]
    pub patient_address_domisili: Option<String>,
    #[serde(default)]
    pub patient_address_rt: Option<String>,
    #[serde(default)]
    pub patient_address_rw: Option<String>,
    #[serde(default)]
    pub patient_address_kelurahan: Option<String>,
    #[serde(default)]
    pub patient_weight: Option<f64>,
    #[serde(default)]
    pub patient_height: Option<f64>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub photo_path: Option<String>,
    #[serde(default)]
    pub answers: Answers,
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

/// Payload for insert and update. `kader_id` is added by the client on insert and is
/// never updated (RLS enforces the same).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreeningInput {
    pub patient_is_wni: bool,
    pub patient_name: String,
    pub patient_nik: Option<String>,
    pub patient_phone: Option<String>,
    pub patient_address: String,
    pub patient_gender: Option<String>,
    pub patient_birth_place: Option<String>,
    pub patient_birth_date: Option<NaiveDate>,
    pub patient_age: Option<i32>,
    pub patient_address_ktp: Option<String>,
    pub patient_address_domisili: Option<String>,
    pub patient_address_rt: Option<String>,
    pub patient_address_rw: Option<String>,
    pub patient_address_kelurahan: Option<String>,
    pub patient_weight: Option<f64>,
    pub patient_height: Option<f64>,
    pub notes: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub photo_path: Option<String>,
    pub answers: Answers,
}

impl From<&Screening> for ScreeningInput {
    fn from(s: &Screening) -> Self {
        Self {
            patient_is_wni: s.patient_is_wni,
            patient_name: s.patient_name.clone(),
            patient_nik: s.patient_nik.clone(),
            patient_phone: s.patient_phone.clone(),
            patient_address: s.patient_address.clone(),
            patient_gender: s.patient_gender.clone(),
            patient_birth_place: s.patient_birth_place.clone(),
            patient_birth_date: s.patient_birth_date,
            patient_age: s.patient_age,
            patient_address_ktp: s.patient_address_ktp.clone(),
            patient_address_domisili: s.patient_address_domisili.clone(),
            patient_address_rt: s.patient_address_rt.clone(),
            patient_address_rw: s.patient_address_rw.clone(),
            patient_address_kelurahan: s.patient_address_kelurahan.clone(),
            patient_weight: s.patient_weight,
            patient_height: s.patient_height,
            notes: s.notes.clone(),
            latitude: s.latitude,
            longitude: s.longitude,
            photo_path: s.photo_path.clone(),
            answers: s.answers.clone(),
        }
    }
}

/// One row of the in-app education list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    pub url: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub storage_path: Option<String>,
}

/// Payload for creating a row in `public.materials`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialInput {
    pub title: String,
    pub description: Option<String>,
    pub url: String,
    pub kind: String,
    pub sort_order: i32,
    pub storage_path: Option<String>,
}

fn default_kind() -> String {
    "download".to_string()
}

/// Port of `UserDetail::getAreaAttribute` / `Str::title` for display labels.
pub fn title_case(input: &str) -> String {
    input
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out = String::new();
                    out.extend(first.to_uppercase());
                    out.push_str(&chars.as_str().to_lowercase());
                    out
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
