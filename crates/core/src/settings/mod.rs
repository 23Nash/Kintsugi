//! App settings: one row, typed columns.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::time::{iso_from_unix, start_of_utc_day, unix_from_date};
use crate::{Error, Pool, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// Most reviews offered per local day.
    pub daily_cap: i64,
    /// Rejected submissions before an AC that make an attempt a struggle.
    pub struggle_threshold: i64,
    /// Longest gap between submissions in one attempt.
    pub session_gap_secs: i64,
    /// The owner's chosen "track failures since" date (ISO UTC); `None` uses the default.
    pub track_failures_since: Option<String>,
    /// The date in force: the chosen one, else 30 days before the start of the UTC day
    /// the first account was added. `None` while there is no account, meaning no cutoff.
    pub effective_track_failures_since: Option<String>,
    /// The owner's chosen Solution folder root; `None` means `<Documents>\Kintsugi Solutions`.
    pub solutions_root: Option<String>,
    /// Port of the Competitive Companion listener on 127.0.0.1, 1024 to 65535.
    pub listener_port: i64,
    /// The owner's own overall level, 0 to 4000; `None` means worked out from first attempts.
    pub level_override: Option<i64>,
}

/// The cutoff in force as unix seconds; failures before it are history.
pub async fn track_failures_cutoff(pool: &Pool) -> Result<Option<i64>> {
    let chosen: Option<i64> =
        sqlx::query_scalar("SELECT unixepoch(track_failures_since) FROM settings WHERE id = 1")
            .fetch_one(pool)
            .await?;
    if chosen.is_some() {
        return Ok(chosen);
    }
    let first: Option<i64> = sqlx::query_scalar("SELECT unixepoch(MIN(created_at)) FROM accounts")
        .fetch_one(pool)
        .await?;
    Ok(first.map(|t| start_of_utc_day(t) - 30 * 86_400))
}

pub async fn get_settings(pool: &Pool) -> Result<Settings> {
    let (
        daily_cap,
        struggle_threshold,
        session_gap_secs,
        track_failures_since,
        solutions_root,
        listener_port,
        level_override,
    ): (
        i64,
        i64,
        i64,
        Option<String>,
        Option<String>,
        i64,
        Option<i64>,
    ) = sqlx::query_as(
        "SELECT daily_cap, struggle_threshold, session_gap_secs, track_failures_since,
                solutions_root, listener_port, level_override
         FROM settings WHERE id = 1",
    )
    .fetch_one(pool)
    .await?;
    Ok(Settings {
        daily_cap,
        struggle_threshold,
        session_gap_secs,
        track_failures_since,
        effective_track_failures_since: track_failures_cutoff(pool).await?.map(iso_from_unix),
        solutions_root,
        listener_port,
        level_override,
    })
}

/// Sets the daily review cap, 1 to 20.
pub async fn set_daily_cap(pool: &Pool, cap: i64) -> Result<Settings> {
    if !(1..=20).contains(&cap) {
        return Err(Error::Validation {
            message: "the daily cap must be between 1 and 20".into(),
            field: Some("dailyCap".into()),
        });
    }
    sqlx::query(
        "UPDATE settings SET daily_cap = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = 1",
    )
    .bind(cap)
    .execute(pool)
    .await?;
    get_settings(pool).await
}

/// Sets the "track failures since" date (`YYYY-MM-DD`, UTC), or clears it with
/// `None` to restore the default.
pub async fn set_track_failures_since(pool: &Pool, date: Option<&str>) -> Result<Settings> {
    let stored = match date {
        None => None,
        Some(text) => {
            let secs = unix_from_date(text).ok_or_else(|| Error::Validation {
                message: "the date must look like 2026-12-01".into(),
                field: Some("trackFailuresSince".into()),
            })?;
            Some(iso_from_unix(secs))
        }
    };
    sqlx::query(
        "UPDATE settings SET track_failures_since = ?,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = 1",
    )
    .bind(stored)
    .execute(pool)
    .await?;
    get_settings(pool).await
}

/// The Solution folder root in force: the chosen one, else `default_root`.
pub async fn effective_solutions_root(pool: &Pool, default_root: &Path) -> Result<PathBuf> {
    let chosen: Option<String> =
        sqlx::query_scalar("SELECT solutions_root FROM settings WHERE id = 1")
            .fetch_one(pool)
            .await?;
    Ok(chosen.map_or_else(|| default_root.to_path_buf(), PathBuf::from))
}

/// Sets the Solution folder root (an absolute path), or restores the default with `None`.
pub async fn set_solutions_root(pool: &Pool, path: Option<&str>) -> Result<Settings> {
    let stored = match path.map(str::trim) {
        None | Some("") => None,
        Some(text) if Path::new(text).is_absolute() => Some(text),
        Some(_) => {
            return Err(Error::Validation {
                message: r"the solutions folder must be a full path, such as C:\Users\you\Code"
                    .into(),
                field: Some("solutionsRoot".into()),
            });
        }
    };
    sqlx::query(
        "UPDATE settings SET solutions_root = ?,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = 1",
    )
    .bind(stored)
    .execute(pool)
    .await?;
    get_settings(pool).await
}

/// Sets the listener port, 1024 to 65535. The caller restarts the listener.
pub async fn set_listener_port(pool: &Pool, port: i64) -> Result<Settings> {
    if !(1024..=65535).contains(&port) {
        return Err(Error::Validation {
            message: "the port must be between 1024 and 65535".into(),
            field: Some("listenerPort".into()),
        });
    }
    sqlx::query(
        "UPDATE settings SET listener_port = ?,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = 1",
    )
    .bind(port)
    .execute(pool)
    .await?;
    get_settings(pool).await
}

/// Sets the overall level, 0 to 4000, or clears it with `None` to use the worked-out level.
pub async fn set_level_override(pool: &Pool, level: Option<i64>) -> Result<Settings> {
    if level.is_some_and(|value| !(0..=4000).contains(&value)) {
        return Err(Error::Validation {
            message: "the level must be between 0 and 4000".into(),
            field: Some("levelOverride".into()),
        });
    }
    sqlx::query(
        "UPDATE settings SET level_override = ?,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = 1",
    )
    .bind(level)
    .execute(pool)
    .await?;
    get_settings(pool).await
}
