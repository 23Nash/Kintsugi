use thiserror::Error;

/// Every error the core crate returns.
#[derive(Debug, Error)]
pub enum Error {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("not found")]
    NotFound,

    #[error("{message}")]
    Validation {
        message: String,
        field: Option<String>,
    },

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error(
        "this database was made by a newer Kintsugi (database version {db}, this app knows up to {app})"
    )]
    NewerDatabase { db: i64, app: i64 },

    #[error("this database has a migration this app does not know (version {version})")]
    UnknownMigration { version: i64 },

    /// The request never got an answer: offline, DNS, TLS, timeout.
    #[error("network error: {0}")]
    Network(String),

    /// The judge kept asking us to slow down after every retry.
    #[error("the judge is rate limiting requests; try again in a minute")]
    RateLimited,

    /// A tool the app starts (Zed, a JDK) is not installed or not found.
    #[error("{0}")]
    ToolMissing(String),

    /// The judge answered with an error or something we can't read.
    #[error("{0}")]
    Upstream(String),
}

pub type Result<T> = std::result::Result<T, Error>;
