//! The Codeforces problem catalogue (`problemset.problems`): fetched at most
//! once every 24 hours, stored whole, and used to fill missing ratings.

use super::codeforces::{self, CatalogueProblem, Codeforces};
use super::http::Fetcher;
use crate::time::iso_from_unix;
use crate::{Pool, Result};

/// The catalogue is stale after this many seconds.
const MAX_AGE_SECS: i64 = 24 * 3600;
/// Key in `fetch_record`.
pub const SOURCE: &str = "codeforces.problemset";

/// What [`refresh_problemset`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refresh {
    /// The last fetch is under 24 hours old.
    Fresh,
    /// The catalogue was replaced with this many problems.
    Fetched(usize),
}

/// Fetches the catalogue when it is missing or older than 24 hours, then fills
/// NULL ratings of synced problems from the stored catalogue. The fill runs
/// even when the fetch is skipped or fails, so it never waits on the judge.
pub async fn refresh_problemset<F: Fetcher>(
    pool: &Pool,
    client: &Codeforces<F>,
    now: i64,
) -> Result<Refresh> {
    let fetched = fetch_if_stale(pool, client, now).await;
    fill_missing_ratings(pool).await?;
    fetched
}

async fn fetch_if_stale<F: Fetcher>(
    pool: &Pool,
    client: &Codeforces<F>,
    now: i64,
) -> Result<Refresh> {
    let last: Option<String> =
        sqlx::query_scalar("SELECT fetched_at FROM fetch_record WHERE source = ?")
            .bind(SOURCE)
            .fetch_optional(pool)
            .await?;
    // Stored times share one fixed-width ISO format, so text order is time order.
    if last.is_some_and(|at| at >= iso_from_unix(now - MAX_AGE_SECS)) {
        return Ok(Refresh::Fresh);
    }
    let catalogue = client.problemset().await?;
    replace_catalogue(pool, &catalogue, now).await?;
    Ok(Refresh::Fetched(catalogue.len()))
}

/// Replaces every catalogue row and the fetch record in one transaction.
async fn replace_catalogue(pool: &Pool, catalogue: &[CatalogueProblem], now: i64) -> Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM problemset WHERE judge = ?")
        .bind(codeforces::JUDGE)
        .execute(&mut *tx)
        .await?;
    for p in catalogue {
        sqlx::query(
            "INSERT OR REPLACE INTO problemset
             (judge, external_id, contest_id, problem_index, name, rating, solved_count, tags)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(codeforces::JUDGE)
        .bind(&p.external_id)
        .bind(p.contest_id.to_string())
        .bind(&p.index)
        .bind(&p.name)
        .bind(p.rating)
        .bind(p.solved_count)
        .bind(serde_json::to_string(&p.tags)?)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query(
        "INSERT INTO fetch_record (source, fetched_at) VALUES (?, ?)
         ON CONFLICT (source) DO UPDATE SET fetched_at = excluded.fetched_at",
    )
    .bind(SOURCE)
    .bind(iso_from_unix(now))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Gives problems with no rating the catalogue's. A stored rating stays.
async fn fill_missing_ratings(pool: &Pool) -> Result<()> {
    sqlx::query(
        "UPDATE problems SET
           rating = (SELECT ps.rating FROM problemset ps
                     WHERE ps.judge = problems.judge AND ps.external_id = problems.external_id),
           updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE judge = ? AND rating IS NULL
           AND EXISTS (SELECT 1 FROM problemset ps
                       WHERE ps.judge = problems.judge AND ps.external_id = problems.external_id
                         AND ps.rating IS NOT NULL)",
    )
    .bind(codeforces::JUDGE)
    .execute(pool)
    .await?;
    Ok(())
}
