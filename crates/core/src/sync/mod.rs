//! Submission sync. Only Codeforces in the MVP.
//!
//! - First sync: pages of 500 from the newest until a short page. Nothing is
//!   marked done until the end, so a failure restarts from the top; the
//!   idempotent import makes the repeat cheap.
//! - Later syncs: pages of 100 until one reaches the cursor.
//! - The cursor stops below the oldest submission still judging, so pending
//!   verdicts are fetched again until they are final.

pub mod codeforces;
pub mod http;
pub mod limiter;
pub mod problemset;

use serde::Serialize;

use crate::accounts::get_account;
use crate::tracker::ImportSummary;
use crate::tracker::submissions::import_in;
use crate::{Error, Pool, Result};
use codeforces::{CfSubmission, Codeforces};
use http::Fetcher;

const BACKFILL_PAGE: u32 = 500;
const INCREMENTAL_PAGE: u32 = 100;

/// Progress after each page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncProgress {
    pub fetched: u32,
    pub inserted: u32,
}

/// What a whole sync reports besides progress.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncOutcome {
    /// One per account that failed, or one if the accounts could not be listed.
    pub errors: Vec<String>,
    /// Problems that did not fail the sync, such as a failed catalogue refresh.
    pub warnings: Vec<String>,
}

/// Syncs every Codeforces account, then refreshes the problem catalogue. The
/// refresh runs even with no accounts. A failed account or refresh is recorded
/// in the outcome and never stops the rest. `on_progress` gets the counts
/// summed over the accounts synced so far.
pub async fn sync_all<F: Fetcher>(
    pool: &Pool,
    client: &Codeforces<F>,
    now: i64,
    mut on_progress: impl FnMut(SyncProgress) + Send,
) -> SyncOutcome {
    let mut outcome = SyncOutcome::default();
    match crate::accounts::list_accounts(pool).await {
        Ok(accounts) => {
            let mut done = SyncProgress {
                fetched: 0,
                inserted: 0,
            };
            for account in accounts.iter().filter(|a| a.judge == codeforces::JUDGE) {
                let base = done;
                let mut last = SyncProgress {
                    fetched: 0,
                    inserted: 0,
                };
                let result = sync_codeforces_account(pool, client, account.id, |p| {
                    last = p;
                    on_progress(SyncProgress {
                        fetched: base.fetched + p.fetched,
                        inserted: base.inserted + p.inserted,
                    });
                })
                .await;
                done = SyncProgress {
                    fetched: base.fetched + last.fetched,
                    inserted: base.inserted + last.inserted,
                };
                if let Err(error) = result {
                    outcome.errors.push(format!("{}: {error}", account.handle));
                }
            }
        }
        Err(error) => outcome.errors.push(error.to_string()),
    }
    if let Err(error) = problemset::refresh_problemset(pool, client, now).await {
        outcome
            .warnings
            .push(format!("Problem list not refreshed: {error}"));
    }
    outcome
}

/// Tracks the highest id seen and the lowest still judging.
#[derive(Debug, Default)]
struct Cursor {
    max_id: Option<i64>,
    min_pending: Option<i64>,
}

impl Cursor {
    fn see(&mut self, page: &[CfSubmission]) {
        for sub in page {
            self.max_id = Some(self.max_id.map_or(sub.id, |m| m.max(sub.id)));
            if sub.is_pending() {
                self.min_pending = Some(self.min_pending.map_or(sub.id, |m| m.min(sub.id)));
            }
        }
    }

    /// The new cursor, or the old one if nothing was seen.
    fn next(&self, old: Option<i64>) -> Option<i64> {
        match (self.max_id, self.min_pending) {
            (None, _) => old,
            (Some(max), None) => Some(max),
            (Some(max), Some(pending)) => Some(max.min(pending - 1)),
        }
    }
}

/// Syncs one Codeforces account and records the outcome on it.
pub async fn sync_codeforces_account<F: Fetcher>(
    pool: &Pool,
    client: &Codeforces<F>,
    account_id: i64,
    mut on_progress: impl FnMut(SyncProgress) + Send,
) -> Result<ImportSummary> {
    let account = get_account(pool, account_id).await?;
    if account.judge != codeforces::JUDGE {
        return Err(Error::Validation {
            message: format!("{} accounts can't sync yet", account.judge),
            field: None,
        });
    }
    sqlx::query(
        "UPDATE sync_state SET last_attempt_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE account_id = ?",
    )
    .bind(account_id)
    .execute(pool)
    .await?;
    let old_cursor: Option<i64> =
        sqlx::query_scalar("SELECT cursor_id FROM sync_state WHERE account_id = ?")
            .bind(account_id)
            .fetch_one(pool)
            .await?;

    let result = run(pool, client, &account.handle, old_cursor, &mut on_progress).await;

    match &result {
        Ok((_, cursor)) => {
            sqlx::query(
                "UPDATE sync_state SET cursor_id = ?, last_error = NULL,
                 last_success_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE account_id = ?",
            )
            .bind(cursor.next(old_cursor))
            .bind(account_id)
            .execute(pool)
            .await?;
        }
        Err(error) => {
            sqlx::query("UPDATE sync_state SET last_error = ? WHERE account_id = ?")
                .bind(error.to_string())
                .bind(account_id)
                .execute(pool)
                .await?;
        }
    }
    result.map(|(summary, _)| summary)
}

async fn run<F: Fetcher>(
    pool: &Pool,
    client: &Codeforces<F>,
    handle: &str,
    old_cursor: Option<i64>,
    on_progress: &mut (impl FnMut(SyncProgress) + Send),
) -> Result<(ImportSummary, Cursor)> {
    let page_size = if old_cursor.is_some() {
        INCREMENTAL_PAGE
    } else {
        BACKFILL_PAGE
    };
    let mut summary = ImportSummary::default();
    let mut cursor = Cursor::default();
    let mut progress = SyncProgress {
        fetched: 0,
        inserted: 0,
    };
    let mut from = 1;
    loop {
        let page = client.user_status(handle, from, page_size).await?;
        let batch: Vec<_> = page.iter().map(CfSubmission::to_imported).collect();
        let mut tx = pool.begin().await?;
        let page_summary = import_in(&mut tx, codeforces::JUDGE, &batch).await?;
        tx.commit().await?;

        summary.add(page_summary);
        cursor.see(&page);
        progress.fetched += page.len() as u32;
        progress.inserted += page_summary.inserted;
        on_progress(progress);

        let reached_cursor = old_cursor.is_some_and(|c| page.iter().any(|s| s.id <= c));
        if (page.len() as u32) < page_size || reached_cursor {
            break;
        }
        from += page_size;
    }
    Ok((summary, cursor))
}
