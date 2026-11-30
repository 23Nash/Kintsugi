//! The HTTP seam. Sync code is generic over [`Fetcher`], so tests serve saved
//! responses and never touch the network.

use std::future::Future;
use std::time::Duration;

use crate::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub url: String,
    pub query: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

pub trait Fetcher: Send + Sync {
    /// Sends a GET. Any HTTP status is a response; only a failure to get one
    /// is an error ([`Error::Network`]).
    fn get(&self, request: &HttpRequest) -> impl Future<Output = Result<HttpResponse>> + Send;
}

/// The real client: rustls on `ring`, the OS certificate store, the system proxy.
#[derive(Debug, Clone)]
pub struct ReqwestFetcher {
    client: reqwest::Client,
}

const USER_AGENT: &str = concat!("kintsugi/", env!("CARGO_PKG_VERSION"));

impl ReqwestFetcher {
    pub fn new() -> Result<Self> {
        // Fails only if a provider is already installed, which is fine.
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| Error::Network(format!("cannot build the HTTP client: {e}")))?;
        Ok(Self { client })
    }
}

impl Fetcher for ReqwestFetcher {
    async fn get(&self, request: &HttpRequest) -> Result<HttpResponse> {
        let response = self
            .client
            .get(&request.url)
            .query(&request.query)
            .send()
            .await
            .map_err(|e| Error::Network(e.without_url().to_string()))?;
        let status = response.status().as_u16();
        let body = response
            .bytes()
            .await
            .map_err(|e| Error::Network(e.without_url().to_string()))?;
        Ok(HttpResponse {
            status,
            body: body.to_vec(),
        })
    }
}
