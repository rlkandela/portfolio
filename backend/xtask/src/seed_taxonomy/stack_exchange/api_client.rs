use std::{thread, time::Duration};

use serde::de::DeserializeOwned;

use crate::seed_taxonomy::{
    cache::Cache,
    stack_exchange::{
        ApiError, HttpClient, Item, ItemSynonym, StackExchangeError, StackExchangeResponse,
    },
};

const SE_API_BASE_URL: &str = "https://api.stackexchange.com/2.3/";

const COMMON_PARAMS: [(&str, &str); 3] = [
    ("site", "stackoverflow"),
    ("order", "desc"),
    ("pagesize", "100"),
];

pub struct StackExchangeClient<C: HttpClient> {
    client: C,
    cache: Box<dyn Cache>,
    base_url: url::Url,
    app_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Cache,
    Network,
}

struct Fetched<T> {
    response: StackExchangeResponse<T>,
    source: Source,
}

impl<T: DeserializeOwned> Fetched<T> {
    fn parse(buf: &[u8], source: Source) -> Result<Self, ApiError> {
        Ok(Self {
            response: serde_json::from_slice(buf)?,
            source,
        })
    }
}

impl<C: HttpClient> StackExchangeClient<C> {
    pub fn new(
        client: C,
        cache: Box<dyn Cache>,
        app_key: Option<String>,
    ) -> Result<Self, ApiError> {
        let base_url = url::Url::parse(SE_API_BASE_URL)?;

        Ok(Self {
            client,
            cache,
            base_url,
            app_key,
        })
    }

    fn fetch<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        sort: &str,
        page: u32,
    ) -> Result<Fetched<T>, ApiError> {
        let fs_safe_endpoint = endpoint.replace('/', "_");
        let cache_key = format!("{fs_safe_endpoint}-{sort}-{page:04}");
        let cached = self.cache.get(&cache_key)?;
        if let Some(cached_response) = cached {
            return Fetched::parse(&cached_response, Source::Cache);
        }
        let req_url = self.base_url.join(endpoint)?;
        println!("GET {}", req_url); // TODO // Replace this with proper logging
        let page = page.to_string();
        let query = COMMON_PARAMS
            .into_iter()
            .chain([("page", page.as_str()), ("sort", sort)])
            .chain(self.app_key.as_deref().map(|key| ("key", key)));
        let response = self.client.get(req_url, query)?;
        if !(200..300).contains(&response.status) {
            return Err(
                serde_json::from_slice::<StackExchangeError>(&response.body).map_or_else(
                    |_| ApiError::Http {
                        status: response.status,
                        body: String::from_utf8_lossy(&response.body).into_owned(),
                    },
                    |se_error| ApiError::Api {
                        status: response.status,
                        error_id: se_error.error_id,
                        message: se_error.error_message,
                        name: se_error.error_name,
                    },
                ),
            );
        }

        self.cache.set(&cache_key, &response.body)?;

        Fetched::parse(&response.body, Source::Network)
    }

    fn fetch_all<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        sort: &str,
        mut should_stop: impl FnMut(&[T]) -> bool,
    ) -> Result<Vec<T>, ApiError> {
        let mut result = vec![];
        let mut page = 1_u32;
        loop {
            let Fetched { response, source } = self.fetch(endpoint, sort, page)?;
            page += 1;
            let should_break =
                !response.has_more || response.items.is_empty() || should_stop(&response.items);
            result.extend(response.items);
            if should_break {
                break;
            }
            if source == Source::Network {
                let backoff = response
                    .backoff
                    .map_or(Duration::from_millis(300), Duration::from_secs);
                thread::sleep(backoff);
            }
        }
        Ok(result)
    }

    pub fn get_tags(&self, min_popularity: usize) -> Result<Vec<Item>, ApiError> {
        let mut tags = self.fetch_all::<Item>("tags", "popular", |items| {
            items.last().is_some_and(|item| item.count < min_popularity)
        })?;
        tags.retain(|item| item.count >= min_popularity);
        Ok(tags)
    }

    pub fn get_tag_synonyms(&self) -> Result<Vec<ItemSynonym>, ApiError> {
        self.fetch_all("tags/synonyms", "creation", |_| false)
    }
}
