use std::io::Write;

use crate::seed_taxonomy::cache::{Cache, CacheError};

pub struct FsCache {
    directory: std::path::PathBuf,
}

impl FsCache {
    pub fn new(directory: std::path::PathBuf) -> Result<Self, CacheError> {
        std::fs::create_dir_all(&directory).map_err(CacheError::io(directory.clone()))?;
        Ok(Self { directory })
    }

    fn valid_char_key(c: char) -> bool {
        c.is_ascii_alphanumeric() || matches!(c, '_' | '-')
    }

    fn path_for(&self, key: &str) -> Result<std::path::PathBuf, CacheError> {
        if !key.is_empty() && key.chars().all(FsCache::valid_char_key) {
            Ok(self.directory.join(key).with_added_extension("cache"))
        } else {
            Err(CacheError::InvalidKey(key.to_string()))
        }
    }
}

impl Cache for FsCache {
    fn set(&self, key: &str, value: &[u8]) -> Result<(), CacheError> {
        let path = self.path_for(key)?;
        let mut tmp = tempfile::NamedTempFile::new_in(&self.directory)
            .map_err(CacheError::io(&self.directory))?;
        tmp.write_all(value).map_err(CacheError::io(tmp.path()))?;
        tmp.persist(&path)
            .map(|_| ())
            .map_err(|e| CacheError::io(path)(e.error))
    }

    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, CacheError> {
        let path = self.path_for(key)?;
        let read_result = std::fs::read(&path);
        match read_result {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            other => other.map(Some).map_err(CacheError::io(path)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Deref;

    use anyhow::Result;
    use rstest::{fixture, rstest};
    use rstest_reuse::{self, *};

    use super::*;

    const KEY: &str = "demo_key";

    struct TestCache {
        cache: FsCache,
        _tmpdir: tempfile::TempDir,
    }

    impl Deref for TestCache {
        type Target = FsCache;

        fn deref(&self) -> &Self::Target {
            &self.cache
        }
    }

    #[fixture]
    fn cache() -> TestCache {
        let dir = tempfile::tempdir().expect("tempdir() to work");
        let cache =
            FsCache::new(dir.path().to_path_buf()).expect("FsCache to be able to write to tempdir");
        TestCache {
            cache,
            _tmpdir: dir,
        }
    }

    #[rstest]
    fn get_returns_none_for_missing_key(cache: TestCache) -> Result<()> {
        let result = cache.get(KEY)?;
        assert_eq!(result, None);
        Ok(())
    }

    #[rstest]
    fn set_then_get_roundtrips(cache: TestCache) -> Result<()> {
        cache.set(KEY, b"demo_value")?;
        let result = cache.get(KEY)?;
        assert_eq!(result.as_deref(), Some(b"demo_value" as &[u8]));
        Ok(())
    }

    #[rstest]
    fn set_overwrites_longer_value(cache: TestCache) -> Result<()> {
        cache.set(KEY, b"omega_long_value_for_demo_purposes")?;
        cache.set(KEY, b"smol")?;
        let result = cache.get(KEY)?;
        assert_eq!(result.as_deref(), Some(b"smol" as &[u8]));
        Ok(())
    }

    #[template]
    #[rstest]
    #[case::empty("")]
    #[case::parent_dir("../x")]
    #[case::absolute("/etc/passwd")]
    #[case::nested_dir("a/b")]
    #[case::dotted_name("a.b")]
    fn invalid_key_cases(#[case] key: &str) {}

    #[apply(invalid_key_cases)]
    fn set_invalid_key_returns_error(cache: TestCache, #[case] key: &str) -> Result<()> {
        let result = cache.set(key, b"will_never_be_set");
        assert!(matches!(result, Err(CacheError::InvalidKey(_))));
        Ok(())
    }

    #[apply(invalid_key_cases)]
    fn get_invalid_key_returns_error(cache: TestCache, #[case] key: &str) -> Result<()> {
        let result = cache.get(key);
        assert!(matches!(result, Err(CacheError::InvalidKey(_))));
        Ok(())
    }
}
