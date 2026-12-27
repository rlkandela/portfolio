use crate::seed_taxonomy::cache::CacheError;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("HTTP transport error")]
    Transport(#[from] ureq::Error),

    #[error("API {status}: {message}")]
    Api {
        status: u16,
        error_id: usize,
        message: String,
        name: String,
    },

    #[error("HTTP {status}: {body}")]
    Http { status: u16, body: String },

    #[error("Cache error")]
    Cache(#[from] CacheError),

    #[error("URL parse error")]
    UrlParse(#[from] url::ParseError),

    #[error("Response deserialization error")]
    Deserialization(#[from] serde_json::Error),
}
