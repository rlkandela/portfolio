mod errors;
mod fs;
mod write_only;

pub use errors::CacheError;
pub use fs::FsCache;
pub use write_only::WriteOnlyCache;

/// Basic caching trait. Valid keys must match:
/// `[a-zA-Z0-9_-]+`
pub trait Cache {
    /// Writes the KV pair
    fn set(&self, key: &str, value: &[u8]) -> Result<(), CacheError>;
    /// Retrieves the value given a key. If the key isn't set returns Ok(None).
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, CacheError>;
}
