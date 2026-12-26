#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("HTTP transport error: {0}")]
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

    #[error("URL parse error: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("Response deserialization error: {0}")]
    Deserialization(#[from] serde_json::Error),
}
