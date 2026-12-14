//! Thin Supabase client: Auth (`/auth/v1`) and PostgREST (`/rest/v1`).
//!
//! No SQL lives here; authorization is enforced by RLS. The anon key identifies the
//! project, the access token identifies the user.

use crate::error::{Error, Result};
use crate::models::{
    Material, MaterialInput, NewsInput, NewsPost, Profile, RegisterInput, RegistrationOption, Role,
    Screening, ScreeningInput, Session,
};
use chrono::Utc;
use reqwest::{Client, RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

pub const BUCKET_MATERIALS: &str = "materials";
pub const BUCKET_SCREENING_PHOTOS: &str = "screening-photos";
pub const BUCKET_AVATARS: &str = "avatars";
pub const BUCKET_NEWS_IMAGES: &str = "news-images";

#[derive(Clone)]
pub struct SupabaseClient {
    http: Client,
    base: String,
    anon_key: String,
}

impl SupabaseClient {
    /// Build a client. The URL/key are validated by the app's config screen; an empty key
    /// still constructs so the UI can show a setup message instead of crashing.
    pub fn new(base: impl Into<String>, anon_key: impl Into<String>) -> Self {
        let base = base.into().trim_end_matches('/').to_string();
        Self {
            http: Client::builder()
                .user_agent(concat!("SITUBA/", env!("CARGO_PKG_VERSION")))
                .build()
                .expect("INFALLIBLE: a reqwest client with rustls always builds"),
            base,
            anon_key: anon_key.into(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base
    }

    fn auth_url(&self, path: &str) -> String {
        format!("{}/auth/v1{path}", self.base)
    }

    fn rest_url(&self, table: &str) -> String {
        format!("{}/rest/v1/{table}", self.base)
    }

    fn storage_url(&self, path: &str) -> String {
        format!("{}/storage/v1{path}", self.base)
    }

    pub fn public_object_url(&self, bucket: &str, object_path: &str) -> String {
        let trimmed = object_path.trim();
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            return normalize_external_url(trimmed).unwrap_or_else(|_| trimmed.to_string());
        }
        format!(
            "{}/storage/v1/object/public/{bucket}/{}",
            self.base,
            encode_storage_path(trimmed)
        )
    }

    /// Resolve a material's URL, falling back to Supabase Storage when the stored URL is
    /// missing, relative, or points to a broken/local host.
    pub fn resolve_material_url(&self, raw_url: &str, storage_path: Option<&str>) -> Option<String> {
        let trimmed = raw_url.trim();
        let clean_storage = storage_path.map(str::trim).filter(|s| !s.is_empty());

        if let Some(sp) = clean_storage {
            if trimmed.is_empty()
                || (trimmed.starts_with('/') && !trimmed.starts_with("/storage/v1/"))
                || is_broken_local_url(trimmed)
            {
                return Some(self.public_object_url(BUCKET_MATERIALS, sp));
            }
        }

        if trimmed.starts_with("/storage/v1/") {
            let candidate = format!("{}{}", self.base, trimmed);
            return normalize_external_url(&candidate).ok();
        }

        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            if !is_broken_local_url(trimmed) {
                return normalize_external_url(trimmed).ok();
            }
            return None;
        }

        clean_storage.map(|sp| self.public_object_url(BUCKET_MATERIALS, sp))
    }

    fn common(&self, req: RequestBuilder) -> RequestBuilder {
        req.header("apikey", &self.anon_key)
            .header("Accept", "application/json")
    }

    fn authed(&self, token: &str, req: RequestBuilder) -> RequestBuilder {
        self.common(req).bearer_auth(token)
    }

    // ---------------------------------------------------------------- Auth

    /// Sign in with a phone number. The number is converted to the derived auth
    /// identifier (`...@situba.invalid`) so no SMS/phone provider is involved.
    pub async fn sign_in(&self, phone: &str, password: &str) -> Result<Session> {
        let resp = self
            .common(self.http.post(self.auth_url("/token")))
            .query(&[("grant_type", "password")])
            .json(&json!({ "email": crate::auth::auth_email(phone), "password": password }))
            .send()
            .await?;
        let mut session: Session = parse_json(resp).await?;
        stamp_expiry(&mut session);
        Ok(session)
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<Session> {
        let resp = self
            .common(self.http.post(self.auth_url("/token")))
            .query(&[("grant_type", "refresh_token")])
            .json(&json!({ "refresh_token": refresh_token }))
            .send()
            .await?;
        let mut session: Session = parse_json(resp).await?;
        stamp_expiry(&mut session);
        Ok(session)
    }

    pub async fn sign_out(&self, access_token: &str) -> Result<()> {
        let resp = self
            .authed(access_token, self.http.post(self.auth_url("/logout")))
            .send()
            .await?;
        parse_empty(resp).await
    }

    pub async fn registration_options(&self) -> Result<Vec<RegistrationOption>> {
        let resp = self
            .common(self.http.post(self.rest_url("rpc/registration_options")))
            .json(&json!({}))
            .send()
            .await?;
        parse_json(resp).await
    }

    pub async fn sign_up(&self, input: &RegisterInput) -> Result<()> {
        let normalized_phone = crate::auth::normalize_phone(&input.phone);
        let email = crate::auth::auth_email(&normalized_phone);
        let mut meta = serde_json::Map::new();
        meta.insert("self_register".into(), json!("true"));
        meta.insert("role".into(), json!(input.role.as_str()));
        meta.insert("name".into(), json!(input.name.trim()));
        meta.insert("phone".into(), json!(normalized_phone));
        if let Some(org) = input.organization.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            meta.insert("organization".into(), json!(org));
        }
        if let Some(addr) = input.address.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            meta.insert("address".into(), json!(addr));
        }
        if let Some(sup) = input.supervisor_id {
            meta.insert("supervisor_id".into(), json!(sup));
        }
        if let Some(kel) = input.kelurahan_user_id {
            meta.insert("kelurahan_user_id".into(), json!(kel));
        }
        if let Some(rw) = input.rw_code.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            meta.insert("rw_code".into(), json!(rw));
        }
        if let Some(rt) = input.rt_code.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            meta.insert("rt_code".into(), json!(rt));
        }

        let resp = self
            .common(self.http.post(self.auth_url("/signup")))
            .json(&json!({
                "email": email,
                "password": input.password,
                "data": Value::Object(meta),
            }))
            .send()
            .await?;
        let body: Value = parse_json(resp).await?;
        if let Some(tok) = body.get("access_token").and_then(Value::as_str) {
            let _ = self.sign_out(tok).await;
        }
        Ok(())
    }

    pub async fn update_password(&self, token: &str, new_password: &str) -> Result<()> {
        let resp = self
            .authed(token, self.http.put(self.auth_url("/user")))
            .json(&json!({ "password": new_password }))
            .send()
            .await?;
        parse_empty(resp).await
    }

    // ------------------------------------------------------------- Profiles

    pub async fn profile(&self, token: &str, id: Uuid) -> Result<Option<Profile>> {
        let rows: Vec<Profile> = parse_json(
            self.authed(token, self.http.get(self.rest_url("profiles")))
                .query(&[("select", "*".to_string()), ("id", format!("eq.{id}"))])
                .send()
                .await?,
        )
        .await?;
        Ok(rows.into_iter().next())
    }

    pub async fn update_profile(
        &self,
        token: &str,
        id: Uuid,
        patch: &Value,
    ) -> Result<Profile> {
        let rows: Vec<Profile> = parse_json(
            self.authed(token, self.http.patch(self.rest_url("profiles")))
                .query(&[("id", format!("eq.{id}")), ("select", "*".to_string())])
                .header("Prefer", "return=representation")
                .json(patch)
                .send()
                .await?,
        )
        .await?;
        rows.into_iter()
            .next()
            .ok_or_else(|| Error::Api("Profil tidak ditemukan setelah disimpan.".into()))
    }

    /// Active kelurahan profiles, ordered by name, for the screening form.
    pub async fn kelurahan_list(&self, token: &str) -> Result<Vec<Profile>> {
        let rows: Vec<Profile> = parse_json(
            self.authed(token, self.http.get(self.rest_url("profiles")))
                .query(&[
                    ("select", "*".to_string()),
                    ("role", "eq.kelurahan".to_string()),
                    ("is_active", "eq.true".to_string()),
                    ("order", "name.asc".to_string()),
                ])
                .send()
                .await?,
        )
        .await?;
        Ok(rows)
    }

    /// Profiles visible to the signed-in user according to RLS (managed kaders, kelurahans,
    /// or all profiles for Pemda).
    pub async fn managed_profiles(&self, token: &str) -> Result<Vec<Profile>> {
        let rows: Vec<Profile> = parse_json(
            self.authed(token, self.http.get(self.rest_url("profiles")))
                .query(&[
                    ("select", "*".to_string()),
                    ("order", "role.asc,name.asc".to_string()),
                ])
                .send()
                .await?,
        )
        .await?;
        Ok(rows)
    }

    pub async fn set_profile_active(
        &self,
        token: &str,
        id: Uuid,
        is_active: bool,
    ) -> Result<Profile> {
        self.update_profile(token, id, &json!({ "is_active": is_active }))
            .await
    }

    pub async fn puskesmas_list(&self, token: &str) -> Result<Vec<Profile>> {
        let rows: Vec<Profile> = parse_json(
            self.authed(token, self.http.get(self.rest_url("profiles")))
                .query(&[
                    ("select", "*".to_string()),
                    ("role", "eq.puskesmas".to_string()),
                    ("is_active", "eq.true".to_string()),
                    ("order", "name.asc".to_string()),
                ])
                .send()
                .await?,
        )
        .await?;
        Ok(rows)
    }

    pub async fn bulk_set_profiles_active(
        &self,
        token: &str,
        role_filter: Option<Role>,
        is_active: bool,
    ) -> Result<Vec<Profile>> {
        let mut req = self
            .authed(token, self.http.patch(self.rest_url("profiles")))
            .query(&[("role", "neq.pemda".to_string()), ("select", "*".to_string())])
            .header("Prefer", "return=representation");
        if let Some(role) = role_filter {
            if role != Role::Pemda {
                req = req.query(&[("role", format!("eq.{}", role.as_str()))]);
            }
        }
        let rows: Vec<Profile> = parse_json(
            req.json(&json!({ "is_active": is_active }))
                .send()
                .await?,
        )
        .await?;
        Ok(rows)
    }

    pub async fn request_puskesmas_partnership(
        &self,
        token: &str,
        kelurahan_id: Uuid,
        puskesmas_id: Uuid,
    ) -> Result<Profile> {
        self.update_profile(
            token,
            kelurahan_id,
            &json!({ "pending_supervisor_id": puskesmas_id }),
        )
        .await
    }

    pub async fn approve_partnership(
        &self,
        token: &str,
        kelurahan_id: Uuid,
        puskesmas_id: Uuid,
    ) -> Result<Profile> {
        self.update_profile(
            token,
            kelurahan_id,
            &json!({
                "supervisor_id": puskesmas_id,
                "pending_supervisor_id": null,
            }),
        )
        .await
    }

    pub async fn detach_partnership(
        &self,
        token: &str,
        kelurahan_id: Uuid,
    ) -> Result<Profile> {
        self.update_profile(
            token,
            kelurahan_id,
            &json!({
                "supervisor_id": null,
                "pending_supervisor_id": null,
            }),
        )
        .await
    }

    pub async fn set_kader_active(
        &self,
        token: &str,
        kader_id: Uuid,
        is_active: bool,
        sync_supervisor_id: Option<Uuid>,
    ) -> Result<Profile> {
        let patch = match (is_active, sync_supervisor_id) {
            (true, Some(sup)) => json!({ "is_active": true, "supervisor_id": sup }),
            _ => json!({ "is_active": is_active }),
        };
        self.update_profile(token, kader_id, &patch).await
    }

    // ----------------------------------------------------------- Screenings

    pub async fn screenings(&self, token: &str, kader_id: Uuid) -> Result<Vec<Screening>> {
        let rows: Vec<Screening> = parse_json(
            self.authed(token, self.http.get(self.rest_url("patient_screenings")))
                .query(&[
                    ("select", "*".to_string()),
                    ("kader_id", format!("eq.{kader_id}")),
                    (
                        "order",
                        "patient_address_kelurahan.asc,patient_address_rw.asc,patient_address_rt.asc,created_at.desc"
                            .to_string(),
                    ),
                ])
                .send()
                .await?,
        )
        .await?;
        Ok(rows)
    }

    /// Screenings visible to the signed-in user according to RLS (own for Kader, supervised
    /// kaders for Puskesmas/Kelurahan, all for Pemda).
    pub async fn all_screenings(&self, token: &str) -> Result<Vec<Screening>> {
        let rows: Vec<Screening> = parse_json(
            self.authed(token, self.http.get(self.rest_url("patient_screenings")))
                .query(&[
                    ("select", "*".to_string()),
                    (
                        "order",
                        "patient_address_kelurahan.asc,patient_address_rw.asc,patient_address_rt.asc,created_at.desc"
                            .to_string(),
                    ),
                ])
                .send()
                .await?,
        )
        .await?;
        Ok(rows)
    }

    pub async fn screening(&self, token: &str, id: Uuid) -> Result<Option<Screening>> {
        let rows: Vec<Screening> = parse_json(
            self.authed(token, self.http.get(self.rest_url("patient_screenings")))
                .query(&[("select", "*".to_string()), ("id", format!("eq.{id}"))])
                .send()
                .await?,
        )
        .await?;
        Ok(rows.into_iter().next())
    }

    pub async fn create_screening(
        &self,
        token: &str,
        kader_id: Uuid,
        input: &ScreeningInput,
    ) -> Result<Screening> {
        let mut body = serde_json::to_value(input)?;
        if let Value::Object(map) = &mut body {
            map.insert("kader_id".into(), json!(kader_id));
        }
        let rows: Vec<Screening> = parse_json(
            self.authed(token, self.http.post(self.rest_url("patient_screenings")))
                .header("Prefer", "return=representation")
                .json(&body)
                .send()
                .await?,
        )
        .await?;
        rows.into_iter()
            .next()
            .ok_or_else(|| Error::Api("Server tidak mengembalikan data skrining.".into()))
    }

    pub async fn update_screening(
        &self,
        token: &str,
        id: Uuid,
        input: &ScreeningInput,
    ) -> Result<Screening> {
        let body = serde_json::to_value(input)?;
        let rows: Vec<Screening> = parse_json(
            self.authed(token, self.http.patch(self.rest_url("patient_screenings")))
                .query(&[("id", format!("eq.{id}")), ("select", "*".to_string())])
                .header("Prefer", "return=representation")
                .json(&body)
                .send()
                .await?,
        )
        .await?;
        rows.into_iter()
            .next()
            .ok_or_else(|| Error::Api("Skrining tidak ditemukan setelah disimpan.".into()))
    }

    pub async fn delete_screening(&self, token: &str, id: Uuid) -> Result<()> {
        let resp = self
            .authed(token, self.http.delete(self.rest_url("patient_screenings")))
            .query(&[("id", format!("eq.{id}"))])
            .send()
            .await?;
        parse_empty(resp).await
    }

    // ------------------------------------------------------------ Materials

    pub async fn materials(&self, token: &str) -> Result<Vec<Material>> {
        let rows: Vec<Material> = parse_json(
            self.authed(token, self.http.get(self.rest_url("materials")))
                .query(&[
                    ("select", "*".to_string()),
                    ("order", "sort_order.asc".to_string()),
                ])
                .send()
                .await?,
        )
        .await?;
        Ok(rows)
    }

    pub async fn create_material(&self, token: &str, input: &MaterialInput) -> Result<Material> {
        let rows: Vec<Material> = parse_json(
            self.authed(token, self.http.post(self.rest_url("materials")))
                .header("Prefer", "return=representation")
                .json(input)
                .send()
                .await?,
        )
        .await?;
        rows.into_iter()
            .next()
            .ok_or_else(|| Error::Api("Server tidak mengembalikan data materi.".into()))
    }

    pub async fn delete_material(&self, token: &str, id: Uuid) -> Result<()> {
        let resp = self
            .authed(token, self.http.delete(self.rest_url("materials")))
            .query(&[("id", format!("eq.{id}"))])
            .send()
            .await?;
        parse_empty(resp).await
    }

    // --------------------------------------------------------- News Posts

    pub async fn news_posts(&self, token: &str) -> Result<Vec<NewsPost>> {
        let rows: Vec<NewsPost> = parse_json(
            self.authed(token, self.http.get(self.rest_url("news_posts")))
                .query(&[
                    ("select", "*".to_string()),
                    ("order", "created_at.desc".to_string()),
                ])
                .send()
                .await?,
        )
        .await?;
        Ok(rows)
    }

    pub async fn news_post(&self, token: &str, id: Uuid) -> Result<Option<NewsPost>> {
        let rows: Vec<NewsPost> = parse_json(
            self.authed(token, self.http.get(self.rest_url("news_posts")))
                .query(&[("select", "*".to_string()), ("id", format!("eq.{id}"))])
                .send()
                .await?,
        )
        .await?;
        Ok(rows.into_iter().next())
    }

    pub async fn create_news(
        &self,
        token: &str,
        user_id: Uuid,
        input: &NewsInput,
    ) -> Result<NewsPost> {
        let body = json!({
            "user_id": user_id,
            "title": input.title,
            "content": input.content,
            "image_path": input.image_path,
            "status": "pending",
        });
        let rows: Vec<NewsPost> = parse_json(
            self.authed(token, self.http.post(self.rest_url("news_posts")))
                .header("Prefer", "return=representation")
                .json(&body)
                .send()
                .await?,
        )
        .await?;
        rows.into_iter()
            .next()
            .ok_or_else(|| Error::Api("Server tidak mengembalikan data berita.".into()))
    }

    pub async fn update_news(&self, token: &str, id: Uuid, patch: &Value) -> Result<NewsPost> {
        let rows: Vec<NewsPost> = parse_json(
            self.authed(token, self.http.patch(self.rest_url("news_posts")))
                .query(&[("id", format!("eq.{id}")), ("select", "*".to_string())])
                .header("Prefer", "return=representation")
                .json(patch)
                .send()
                .await?,
        )
        .await?;
        rows.into_iter()
            .next()
            .ok_or_else(|| Error::Api("Berita tidak ditemukan setelah disimpan.".into()))
    }

    pub async fn publish_news(
        &self,
        token: &str,
        id: Uuid,
        publisher_id: Uuid,
    ) -> Result<NewsPost> {
        self.update_news(
            token,
            id,
            &json!({
                "status": "published",
                "published_at": Utc::now().to_rfc3339(),
                "published_by": publisher_id,
            }),
        )
        .await
    }

    pub async fn unpublish_news(&self, token: &str, id: Uuid) -> Result<NewsPost> {
        self.update_news(
            token,
            id,
            &json!({
                "status": "pending",
                "published_at": null,
                "published_by": null,
            }),
        )
        .await
    }

    pub async fn delete_news(&self, token: &str, id: Uuid) -> Result<()> {
        let resp = self
            .authed(token, self.http.delete(self.rest_url("news_posts")))
            .query(&[("id", format!("eq.{id}"))])
            .send()
            .await?;
        parse_empty(resp).await
    }

    // -------------------------------------------------------------- Storage

    pub async fn upload_object(
        &self,
        token: &str,
        bucket: &str,
        object_path: &str,
        bytes: Vec<u8>,
        content_type: &str,
        upsert: bool,
    ) -> Result<String> {
        let clean_path = object_path.trim_start_matches('/').to_string();
        let encoded = encode_storage_path(&clean_path);
        let resp = self
            .authed(
                token,
                self.http
                    .post(self.storage_url(&format!("/object/{bucket}/{encoded}"))),
            )
            .header("Content-Type", content_type)
            .header("x-upsert", if upsert { "true" } else { "false" })
            .body(bytes)
            .send()
            .await?;
        parse_empty(resp).await?;
        Ok(clean_path)
    }

    pub async fn delete_object(&self, token: &str, bucket: &str, object_path: &str) -> Result<()> {
        let clean_path = object_path.trim_start_matches('/');
        let resp = self
            .authed(
                token,
                self.http
                    .delete(self.storage_url(&format!("/object/{bucket}"))),
            )
            .json(&json!({ "prefixes": [clean_path] }))
            .send()
            .await?;
        parse_empty(resp).await
    }

    pub async fn create_signed_url(
        &self,
        token: &str,
        bucket: &str,
        object_path: &str,
        expires_in: u64,
    ) -> Result<String> {
        #[derive(Deserialize)]
        struct SignedUrlResponse {
            #[serde(rename = "signedURL", alias = "signedUrl")]
            signed_url: String,
        }

        let encoded = encode_storage_path(object_path);
        let resp = self
            .authed(
                token,
                self.http
                    .post(self.storage_url(&format!("/object/sign/{bucket}/{encoded}"))),
            )
            .json(&json!({ "expiresIn": expires_in }))
            .send()
            .await?;
        let parsed: SignedUrlResponse = parse_json(resp).await?;
        Ok(normalize_signed_url(&self.base, &parsed.signed_url))
    }
}

/// Validate and normalize an external HTTP(S) URL for safe opening in a browser.
pub fn normalize_external_url(raw: &str) -> std::result::Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Tautan kosong atau tidak tersedia.".to_string());
    }
    let rest = if let Some(r) = trimmed.strip_prefix("https://") {
        ("https://", r)
    } else if let Some(r) = trimmed.strip_prefix("http://") {
        ("http://", r)
    } else {
        return Err("Tautan harus menggunakan protokol http:// atau https://.".to_string());
    };
    let host_part = rest.1.split(['/', '?', '#']).next().unwrap_or("");
    if host_part.is_empty() {
        return Err("Tautan tidak memiliki host yang valid.".to_string());
    }

    let mut out = String::with_capacity(trimmed.len() + 8);
    out.push_str(rest.0);
    for ch in rest.1.chars() {
        if ch == ' ' {
            out.push_str("%20");
        } else if ch.is_control() {
            continue;
        } else {
            out.push(ch);
        }
    }
    Ok(out)
}

/// Google Maps search URL for a screening coordinate pair.
pub fn google_maps_url(lat: f64, lng: f64) -> String {
    format!("https://www.google.com/maps/search/?api=1&query={lat},{lng}")
}

fn is_broken_local_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let after_scheme = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let host_port = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host = host_port.split(':').next().unwrap_or("");
    host == "localhost"
        || host == "127.0.0.1"
        || host == "0.0.0.0"
        || host.ends_with(".test")
        || host.ends_with(".local")
        || host.ends_with(".invalid")
}

fn normalize_signed_url(base: &str, signed: &str) -> String {
    let base = base.trim_end_matches('/');
    if signed.starts_with("http://") || signed.starts_with("https://") {
        signed.to_string()
    } else if signed.starts_with("/storage/v1/") {
        format!("{base}{signed}")
    } else if signed.starts_with('/') {
        format!("{base}/storage/v1{signed}")
    } else {
        format!("{base}/storage/v1/{signed}")
    }
}

pub fn encode_storage_path(path: &str) -> String {
    path.trim_start_matches('/')
        .split('/')
        .filter(|seg| !seg.is_empty())
        .map(encode_segment)
        .collect::<Vec<_>>()
        .join("/")
}

fn encode_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.as_bytes() {
        let ch = *byte as char;
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '~' | '-') {
            out.push(ch);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

fn stamp_expiry(session: &mut Session) {
    if session.expires_at.is_none() {
        let ttl = if session.expires_in > 0 {
            session.expires_in
        } else {
            3600
        };
        session.expires_at = Some(Utc::now().timestamp() + ttl);
    }
}

async fn parse_json<T: DeserializeOwned>(resp: Response) -> Result<T> {
    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        return Err(Error::Api(error_message(status, &text)));
    }
    serde_json::from_str(&text).map_err(Error::from)
}

async fn parse_empty(resp: Response) -> Result<()> {
    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        return Err(Error::Api(error_message(status, &text)));
    }
    Ok(())
}

/// Supabase errors are either `{ "message": ... }`, `{ "error_description": ... }` or a
/// plain string. Produce one readable sentence and keep the status code.
fn error_message(status: StatusCode, body: &str) -> String {
    let parsed = serde_json::from_str::<Value>(body).ok();
    if parsed
        .as_ref()
        .and_then(|v| v.get("error_code"))
        .and_then(Value::as_str)
        == Some("phone_provider_disabled")
    {
        return "Login nomor HP belum diaktifkan di proyek Supabase.".to_string();
    }

    let detail = parsed
        .as_ref()
        .and_then(|v| {
            v.get("error_description")
                .or_else(|| v.get("msg"))
                .or_else(|| v.get("message"))
                .or_else(|| v.get("error"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| body.trim().to_string());

    if detail.contains("Invalid login credentials") {
        return "Nomor HP atau password salah.".to_string();
    }
    if detail.contains("Phone logins are disabled") {
        return "Login nomor HP belum diaktifkan di server Supabase (Authentication > Providers > Phone).".to_string();
    }

    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            if detail.is_empty() {
                "Sesi tidak valid atau Anda tidak memiliki akses.".to_string()
            } else {
                detail
            }
        }
        _ => {
            if detail.is_empty() {
                format!("Server menolak permintaan ({status}).")
            } else {
                detail
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_path_encoding_preserves_slashes_and_unreserved() {
        assert_eq!(
            encode_storage_path("/kader-1/Lembar balik (v1).pdf"),
            "kader-1/Lembar%20balik%20%28v1%29.pdf"
        );
        assert_eq!(
            encode_storage_path("user_1/avatar-2026.png"),
            "user_1/avatar-2026.png"
        );
    }

    #[test]
    fn public_object_url_builds_clean_url() {
        let client = SupabaseClient::new("https://example.supabase.co/", "anon");
        assert_eq!(
            client.public_object_url(BUCKET_MATERIALS, "/folder/Lembar balik.pdf"),
            "https://example.supabase.co/storage/v1/object/public/materials/folder/Lembar%20balik.pdf"
        );
    }

    #[test]
    fn signed_url_normalization_handles_relative_and_absolute() {
        assert_eq!(
            normalize_signed_url("https://example.supabase.co/", "/object/sign/b/a.jpg?token=x"),
            "https://example.supabase.co/storage/v1/object/sign/b/a.jpg?token=x"
        );
        assert_eq!(
            normalize_signed_url("https://example.supabase.co", "/storage/v1/object/sign/b/a.jpg?token=x"),
            "https://example.supabase.co/storage/v1/object/sign/b/a.jpg?token=x"
        );
        assert_eq!(
            normalize_signed_url("https://example.supabase.co", "object/sign/b/a.jpg?token=x"),
            "https://example.supabase.co/storage/v1/object/sign/b/a.jpg?token=x"
        );
        assert_eq!(
            normalize_signed_url("https://example.supabase.co", "https://cdn.example.com/signed"),
            "https://cdn.example.com/signed"
        );
    }

    #[test]
    fn public_object_url_avoids_double_prefix_for_full_urls() {
        let client = SupabaseClient::new("https://example.supabase.co/", "anon");
        assert_eq!(
            client.public_object_url(BUCKET_MATERIALS, "https://cdn.example.com/Lembar balik.pdf"),
            "https://cdn.example.com/Lembar%20balik.pdf"
        );
    }

    #[test]
    fn material_url_resolution_fixes_broken_and_relative_urls() {
        let client = SupabaseClient::new("https://example.supabase.co", "anon");
        assert_eq!(
            client.resolve_material_url("http://localhost:8000/pdf/Lembar balik.pdf", Some("lembar-balik.pdf")),
            Some("https://example.supabase.co/storage/v1/object/public/materials/lembar-balik.pdf".to_string())
        );
        assert_eq!(
            client.resolve_material_url("/pdf/Lembar balik.pdf", Some("Lembar balik.pdf")),
            Some("https://example.supabase.co/storage/v1/object/public/materials/Lembar%20balik.pdf".to_string())
        );
        assert_eq!(
            client.resolve_material_url("/storage/v1/object/public/materials/Lembar balik.pdf", None),
            Some("https://example.supabase.co/storage/v1/object/public/materials/Lembar%20balik.pdf".to_string())
        );
        assert_eq!(
            client.resolve_material_url("https://example.supabase.co/storage/v1/object/public/materials/Lembar balik.pdf", None),
            Some("https://example.supabase.co/storage/v1/object/public/materials/Lembar%20balik.pdf".to_string())
        );
        assert_eq!(client.resolve_material_url("http://situba.test/file.pdf", None), None);
        assert_eq!(client.resolve_material_url("", None), None);
    }

    #[test]
    fn external_url_validation_and_google_maps_url() {
        assert_eq!(
            normalize_external_url(" https://example.com/Lembar balik.pdf "),
            Ok("https://example.com/Lembar%20balik.pdf".to_string())
        );
        assert!(normalize_external_url("").is_err());
        assert!(normalize_external_url("javascript:alert(1)").is_err());
        assert!(normalize_external_url("/relative/path").is_err());
        assert_eq!(
            google_maps_url(-7.5755, 110.8243),
            "https://www.google.com/maps/search/?api=1&query=-7.5755,110.8243"
        );
    }
}
