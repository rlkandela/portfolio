use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum OffersError {
    #[error("Connection Error: {}", path.display())]
    Connection {
        path: PathBuf,
        source: rusqlite::Error,
    },

    #[error("Failed to query offers")]
    Query(#[from] rusqlite::Error),
}

impl OffersError {
    pub fn connection(path: impl Into<PathBuf>) -> impl FnOnce(rusqlite::Error) -> Self {
        let path = path.into();
        move |e| OffersError::Connection { path, source: e }
    }
}
