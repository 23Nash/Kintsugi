//! What to solve next: unsubmitted Codeforces problems from the stored
//! catalogue, easiest band first by popularity.

use serde::Serialize;

use crate::practice::problem_page_url;
use crate::sync::problemset::SOURCE;
use crate::{Pool, Result};

/// Suggestions show at most this many problems.
const LIMIT: i64 = 3;
/// Rating band, inclusive.
const MIN_RATING: i64 = 800;
const MAX_RATING: i64 = 1000;

/// A catalogue problem the owner has not submitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub judge: String,
    pub external_id: String,
    pub name: String,
    pub rating: i64,
    pub solved_count: i64,
    /// The problem's page on its judge.
    pub url: String,
    /// A Solution folder exists for it.
    pub started: bool,
}

/// Up to 3 problems rated 800 to 1000 with no submission by the owner, most
/// solved first, then by external id.
pub async fn suggestions(pool: &Pool) -> Result<Vec<Suggestion>> {
    let rows: Vec<(String, String, String, i64, i64, bool)> = sqlx::query_as(
        "SELECT ps.judge, ps.external_id, ps.name, ps.rating, ps.solved_count,
                EXISTS (SELECT 1 FROM solution_folders sf
                        WHERE sf.judge = ps.judge AND sf.external_id = ps.external_id)
         FROM problemset ps
         WHERE ps.rating BETWEEN ? AND ?
           AND NOT EXISTS (SELECT 1 FROM problems p
                           JOIN submissions s ON s.problem_id = p.id
                           WHERE p.judge = ps.judge AND p.external_id = ps.external_id)
         ORDER BY ps.solved_count DESC, ps.external_id ASC
         LIMIT ?",
    )
    .bind(MIN_RATING)
    .bind(MAX_RATING)
    .bind(LIMIT)
    .fetch_all(pool)
    .await?;
    let mut found = Vec::with_capacity(rows.len());
    for (judge, external_id, name, rating, solved_count, started) in rows {
        let url = problem_page_url(pool, &judge, &external_id).await?;
        found.push(Suggestion {
            judge,
            external_id,
            name,
            rating,
            solved_count,
            url,
            started,
        });
    }
    Ok(found)
}

/// When the catalogue was last fetched, or `None` if never.
pub async fn catalogue_fetched_at(pool: &Pool) -> Result<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT fetched_at FROM fetch_record WHERE source = ?")
            .bind(SOURCE)
            .fetch_optional(pool)
            .await?,
    )
}
