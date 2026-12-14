use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Koneksi ke server gagal: {0}")]
    Http(#[from] reqwest::Error),

    #[error("{0}")]
    Api(String),

    #[error("Jawaban server tidak dikenali: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Gagal membuat berkas Excel: {0}")]
    Xlsx(#[from] rust_xlsxwriter::XlsxError),

    #[error("Konfigurasi belum lengkap: {0}")]
    Config(String),
}

impl Error {
    /// A short, user-facing sentence. Network failures are the common case here, so they
    /// get a plain Indonesian message instead of the raw reqwest chain.
    pub fn user_message(&self) -> String {
        match self {
            Error::Http(e) if e.is_connect() || e.is_timeout() => {
                "Tidak dapat terhubung ke server. Periksa koneksi internet Anda.".to_string()
            }
            other => other.to_string(),
        }
    }
}
