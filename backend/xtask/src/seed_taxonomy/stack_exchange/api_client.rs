use std::{thread, time::Duration};

use serde::de::DeserializeOwned;

use crate::seed_taxonomy::stack_exchange::{
    ApiError, HttpClient, Item, ItemSynonym, StackExchangeError, StackExchangeResponse,
};

const SE_API_BASE_URL: &str = "https://api.stackexchange.com/2.3/";

const COMMON_PARAMS: [(&str, &str); 3] = [
    ("site", "stackoverflow"),
    ("order", "desc"),
    ("pagesize", "100"),
];

pub struct StackExchangeClient<C: HttpClient> {
    client: C,
    base_url: url::Url,
    app_key: Option<String>,
}

impl<C: HttpClient> StackExchangeClient<C> {
    pub fn new(client: C, app_key: Option<String>) -> Result<Self, ApiError> {
        let base_url = url::Url::parse(SE_API_BASE_URL)?;

        Ok(Self {
            client,
            base_url,
            app_key,
        })
    }

    fn fetch<'a, T: DeserializeOwned>(
        &'a self,
        req_url: &url::Url,
        params: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<StackExchangeResponse<T>, ApiError> {
        println!("GET {}", req_url); // TODO // Replace this with proper logging
        let query = COMMON_PARAMS
            .into_iter()
            .chain(params)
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

        Ok(serde_json::from_slice(&response.body)?)
    }

    pub fn get_tags(&self, min_popularity: usize) -> Result<Vec<Item>, ApiError> {
        let req_url = self.base_url.join("tags")?;
        let mut result = vec![];
        let mut page = 1_u32;
        loop {
            let mut should_break = false;
            let response =
                self.fetch::<Item>(&req_url, [("sort", "popular"), ("page", &page.to_string())])?;
            page += 1;
            let Some(last_item) = response.items.last() else {
                break;
            };
            if last_item.count < min_popularity {
                should_break = true;
            }
            if !response.has_more {
                should_break = true;
            }
            result.extend(
                response
                    .items
                    .into_iter()
                    .filter(|item| item.count >= min_popularity),
            );
            if should_break {
                break;
            }
            if let Some(backoff) = response.backoff {
                thread::sleep(Duration::from_secs(backoff));
            } else {
                thread::sleep(Duration::from_millis(300));
            }
            // TODO // Remove this
            if page >= 3 {
                break;
            }
        }

        Ok(result)
    }

    pub fn get_tag_synonyms(&self) -> Result<Vec<ItemSynonym>, ApiError> {
        let req_url = self.base_url.join("tags/synonyms")?;
        let mut result = vec![];
        let mut page = 1_u32;
        loop {
            let response = self.fetch::<ItemSynonym>(
                &req_url,
                [("sort", "creation"), ("page", &page.to_string())],
            )?;
            page += 1;
            result.extend(response.items);
            if !response.has_more {
                break;
            }
            if let Some(backoff) = response.backoff {
                thread::sleep(Duration::from_secs(backoff));
            } else {
                thread::sleep(Duration::from_millis(300));
            }
            // TODO // Remove this
            if page >= 3 {
                break;
            }
        }
        Ok(result)
    }
}
