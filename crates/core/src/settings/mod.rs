//! App settings: one row, typed columns.

use serde::{Deserialize, Serialize};

use crate::{Error, Pool, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// Most reviews offered per local day.
    pub daily_cap: i64,
    /// Rejected submissions before an AC that make an attempt a struggle.
    pub struggle_threshold: i64,
    /// Longest gap between submissions in one attempt.
    pub session_gap_secs: i64,
}

pub async fn get_settings(pool: &Pool) -> Result<Settings> {
    let (daily_cap, struggle_threshold, session_gap_secs): (i64, i64, i64) = sqlx::query_as(
        "SELECT daily_cap, struggle_threshold, session_gap_secs FROM settings WHERE id = 1",
    )
    .fetch_one(pool)
    .await?;
    Ok(Settings {
        daily_cap,
        struggle_threshold,
        session_gap_secs,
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
