use std::time::Duration;

use crate::seed_taxonomy::stack_exchange::ApiError;

pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Trait to allow generics for testing purposes
pub trait HttpClient {
    fn get<'a>(
        &self,
        url: impl AsRef<str>,
        query: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<HttpResponse, ApiError>;
}

pub struct UreqClient {
    agent: ureq::Agent,
}

impl UreqClient {
    pub fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(3)))
            .build();
        Self {
            agent: config.into(),
        }
    }
}

impl HttpClient for UreqClient {
    fn get<'a>(
        &self,
        url: impl AsRef<str>,
        query: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<HttpResponse, ApiError> {
        let mut response = self.agent.get(url.as_ref()).query_pairs(query).call()?;
        Ok(HttpResponse {
            status: response.status().into(),
            body: response.body_mut().read_to_vec()?,
        })
    }
}
