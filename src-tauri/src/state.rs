use std::sync::Arc;

use tracker_core::Pool;
use tracker_core::sync::codeforces::Codeforces;
use tracker_core::sync::http::ReqwestFetcher;

use crate::error::CommandError;

/// Database handle stored in Tauri's managed state.
pub enum DbState {
    Ready(Pool),
    /// Opening failed at startup; the message is shown to the user.
    Failed(String),
}

impl DbState {
    /// The pool, or a `databaseUnavailable` error when startup failed.
    pub fn pool(&self) -> Result<&Pool, CommandError> {
        match self {
            DbState::Ready(pool) => Ok(pool),
            DbState::Failed(message) => Err(CommandError::unavailable(message)),
        }
    }
}

/// The judge clients, built once at startup. Building the HTTP client can only
/// fail if the TLS setup does; that is kept as a message, like [`DbState`].
pub struct Judges {
    codeforces: Result<Arc<Codeforces<ReqwestFetcher>>, String>,
}

impl Judges {
    pub fn new() -> Self {
        let codeforces = ReqwestFetcher::new()
            .map(|fetcher| Arc::new(Codeforces::new(fetcher)))
            .map_err(|error| {
                log::error!("cannot build the HTTP client: {error}");
                error.to_string()
            });
        Self { codeforces }
    }

    pub fn codeforces(&self) -> Result<Arc<Codeforces<ReqwestFetcher>>, CommandError> {
        self.codeforces
            .clone()
            .map_err(|message| CommandError::from(tracker_core::Error::Network(message)))
    }
}
