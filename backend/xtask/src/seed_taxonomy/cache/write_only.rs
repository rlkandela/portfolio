use crate::seed_taxonomy::cache::{Cache, CacheError};

pub struct WriteOnlyCache<C> {
    inner_cache: C,
}

impl<C> WriteOnlyCache<C> {
    pub fn wrap(inner_cache: C) -> Self {
        Self { inner_cache }
    }
}

impl<C: Cache> Cache for WriteOnlyCache<C> {
    fn set(&self, key: &str, value: &[u8]) -> Result<(), CacheError> {
        self.inner_cache.set(key, value)
    }

    fn get(&self, _key: &str) -> Result<Option<Vec<u8>>, CacheError> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, collections::HashMap};

    use anyhow::Result;
    use rstest::{fixture, rstest};

    use super::*;

    const KEY: &str = "demo_key";

    #[derive(Debug, Default)]
    struct StubCache {
        map: RefCell<HashMap<String, Vec<u8>>>,
    }

    impl Cache for StubCache {
        fn get(&self, key: &str) -> Result<Option<Vec<u8>>, CacheError> {
            Ok(self.map.borrow().get(key).cloned())
        }
        fn set(&self, key: &str, value: &[u8]) -> Result<(), CacheError> {
            self.map
                .borrow_mut()
                .insert(key.to_string(), value.to_vec());
            Ok(())
        }
    }

    #[fixture]
    fn cache() -> WriteOnlyCache<StubCache> {
        WriteOnlyCache::wrap(StubCache::default())
    }

    #[rstest]
    fn sets_can_be_read_from_inner_cache(cache: WriteOnlyCache<StubCache>) -> Result<()> {
        let expected_value = b"demo_value".to_vec();
        cache.set(KEY, &expected_value)?;
        let value = cache.inner_cache.get(KEY)?;
        assert_eq!(Some(expected_value), value);
        Ok(())
    }

    #[rstest]
    fn set_value_cannot_be_read_back(cache: WriteOnlyCache<StubCache>) -> Result<()> {
        let set_value = b"demo_value".to_vec();
        cache.set(KEY, &set_value)?;
        let value = cache.get(KEY)?;
        assert_eq!(None, value);
        Ok(())
    }
}
