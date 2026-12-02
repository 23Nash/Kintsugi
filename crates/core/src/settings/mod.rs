//! App settings: one row, typed columns.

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
    let (daily_cap, struggle_threshold, session_gap_secs, track_failures_since): (
        i64,
        i64,
        i64,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT daily_cap, struggle_threshold, session_gap_secs, track_failures_since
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
