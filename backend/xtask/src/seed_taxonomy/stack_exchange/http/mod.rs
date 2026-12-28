mod ureq_client;

pub use ureq_client::UreqClient;

use crate::seed_taxonomy::stack_exchange::ApiError;

pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

pub trait HttpClient {
    fn get<'a>(
        &self,
        url: impl AsRef<str>,
        query: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<HttpResponse, ApiError>;
}
