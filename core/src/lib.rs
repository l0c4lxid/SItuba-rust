//! SITUBA core: domain types, screening rules, Supabase Auth/PostgREST client and export.

pub mod auth;
pub mod client;
pub mod error;
pub mod export;
pub mod models;
pub mod screening;
pub mod updater;

pub use client::{
    SupabaseClient, BUCKET_AVATARS, BUCKET_MATERIALS, BUCKET_NEWS_IMAGES,
    BUCKET_SCREENING_PHOTOS,
};
pub use error::{Error, Result};
pub use models::{
    Answers, Material, MaterialInput, NewsInput, NewsPost, Profile, RegisterInput,
    RegistrationOption, Role, Screening, ScreeningInput, Session,
};
pub use updater::{
    DownloadProgress, UpdateArtifact, UpdateChannel, UpdateCheckResult, UpdateInfo,
    UpdateManifest,
};

/// Screenings page size, matching the Laravel list.
pub const PAGE_SIZE: usize = 10;
