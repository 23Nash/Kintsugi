//! Problems: one row per problem on a judge, keyed by `(judge, external_id)`.

use serde::Deserialize;
use sqlx::SqliteConnection;

use crate::{Error, Result};

/// A problem as a sync adapter or the owner describes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProblem {
    pub judge: String,
    pub external_id: String,
    pub name: String,
    pub url: Option<String>,
    pub rating: Option<i64>,
    pub contest_id: Option<String>,
    pub problem_index: Option<String>,
}

/// Whether [`upsert_problem`] made a new row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Upserted {
    Created(i64),
    Existing(i64),
}

impl Upserted {
    pub(crate) fn id(self) -> i64 {
        match self {
            Upserted::Created(id) | Upserted::Existing(id) => id,
        }
    }
}

type ExistingRow = (
    i64,
    String,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
);

/// Inserts the problem, or updates it in place. A `None` url or rating keeps
/// the stored value, since judges often add a rating after a contest.
pub(crate) async fn upsert_problem(
    conn: &mut SqliteConnection,
    new: &NewProblem,
) -> Result<Upserted> {
    if new.name.trim().is_empty() {
        return Err(Error::Validation {
            message: "problem name is empty".into(),
            field: Some("name".into()),
        });
    }
    let existing: Option<ExistingRow> = sqlx::query_as(
        "SELECT id, name, url, rating, contest_id, problem_index FROM problems
         WHERE judge = ? AND external_id = ?",
    )
    .bind(&new.judge)
    .bind(&new.external_id)
    .fetch_optional(&mut *conn)
    .await?;

    let Some((id, name, url, rating, contest_id, problem_index)) = existing else {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO problems (judge, external_id, name, url, rating, contest_id, problem_index)
             VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(&new.judge)
        .bind(&new.external_id)
        .bind(&new.name)
        .bind(&new.url)
        .bind(new.rating)
        .bind(&new.contest_id)
        .bind(&new.problem_index)
        .fetch_one(&mut *conn)
        .await
        .map_err(|e| match e.as_database_error() {
            Some(db) if db.is_foreign_key_violation() => Error::Validation {
                message: format!("unknown judge {:?}", new.judge),
                field: Some("judge".into()),
            },
            _ => Error::Database(e),
        })?;
        return Ok(Upserted::Created(id));
    };

    let next_url = new.url.clone().or(url.clone());
    let next_rating = new.rating.or(rating);
    let next_contest = new.contest_id.clone().or(contest_id.clone());
    let next_index = new.problem_index.clone().or(problem_index.clone());
    let changed = name != new.name
        || next_url != url
        || next_rating != rating
        || next_contest != contest_id
        || next_index != problem_index;
    if changed {
        sqlx::query(
            "UPDATE problems SET name = ?, url = ?, rating = ?, contest_id = ?, problem_index = ?,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?",
        )
        .bind(&new.name)
        .bind(next_url)
        .bind(next_rating)
        .bind(next_contest)
        .bind(next_index)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(Upserted::Existing(id))
}
