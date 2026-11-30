//! Submissions: the facts everything else is derived from.

use sqlx::SqliteConnection;

use super::problems::{NewProblem, Upserted, upsert_problem};
use super::verdict::Verdict;
use crate::{Pool, Result};

/// One submission from a sync adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedSubmission {
    /// The judge's submission id, unique per judge.
    pub external_id: String,
    pub problem: NewProblem,
    pub verdict: Verdict,
    pub raw_verdict: Option<String>,
    pub language: Option<String>,
    /// Unix seconds.
    pub submitted_at: i64,
    pub time_ms: Option<i64>,
    pub memory_bytes: Option<i64>,
}

/// What [`import_submissions`] did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportSummary {
    pub inserted: u32,
    pub updated: u32,
    pub unchanged: u32,
    pub problems_created: u32,
}

impl ImportSummary {
    pub fn add(&mut self, other: ImportSummary) {
        self.inserted += other.inserted;
        self.updated += other.updated;
        self.unchanged += other.unchanged;
        self.problems_created += other.problems_created;
    }
}

/// Imports a batch in one transaction. Safe to repeat: a submission already
/// stored is updated only if the judge changed it (pending to final, a hack).
pub async fn import_submissions(
    pool: &Pool,
    judge: &str,
    batch: &[ImportedSubmission],
) -> Result<ImportSummary> {
    let mut tx = pool.begin().await?;
    let summary = import_in(&mut tx, judge, batch).await?;
    tx.commit().await?;
    Ok(summary)
}

type StoredRow = (
    i64,
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
);

/// [`import_submissions`] on a caller's connection, so sync can commit a page
/// together with its cursor.
pub(crate) async fn import_in(
    conn: &mut SqliteConnection,
    judge: &str,
    batch: &[ImportedSubmission],
) -> Result<ImportSummary> {
    let mut summary = ImportSummary::default();
    for sub in batch {
        let mut problem = sub.problem.clone();
        problem.judge = judge.to_owned();
        let upserted = upsert_problem(conn, &problem).await?;
        if matches!(upserted, Upserted::Created(_)) {
            summary.problems_created += 1;
        }
        let problem_id = upserted.id();

        let stored: Option<StoredRow> = sqlx::query_as(
            "SELECT id, problem_id, verdict, raw_verdict, language, time_ms, memory_bytes
             FROM submissions WHERE judge = ? AND external_id = ?",
        )
        .bind(judge)
        .bind(&sub.external_id)
        .fetch_optional(&mut *conn)
        .await?;

        match stored {
            None => {
                sqlx::query(
                    "INSERT INTO submissions (problem_id, judge, external_id, source, verdict,
                     raw_verdict, language, submitted_at, time_ms, memory_bytes)
                     VALUES (?, ?, ?, 'sync', ?, ?, ?,
                     strftime('%Y-%m-%dT%H:%M:%fZ', ?, 'unixepoch'), ?, ?)",
                )
                .bind(problem_id)
                .bind(judge)
                .bind(&sub.external_id)
                .bind(sub.verdict.as_str())
                .bind(&sub.raw_verdict)
                .bind(&sub.language)
                .bind(sub.submitted_at)
                .bind(sub.time_ms)
                .bind(sub.memory_bytes)
                .execute(&mut *conn)
                .await?;
                summary.inserted += 1;
            }
            Some((id, stored_problem, verdict, raw, language, time_ms, memory)) => {
                let same = stored_problem == problem_id
                    && verdict == sub.verdict.as_str()
                    && raw == sub.raw_verdict
                    && language == sub.language
                    && time_ms == sub.time_ms
                    && memory == sub.memory_bytes;
                if same {
                    summary.unchanged += 1;
                } else {
                    sqlx::query(
                        "UPDATE submissions SET problem_id = ?, verdict = ?, raw_verdict = ?,
                         language = ?, time_ms = ?, memory_bytes = ?,
                         updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?",
                    )
                    .bind(problem_id)
                    .bind(sub.verdict.as_str())
                    .bind(&sub.raw_verdict)
                    .bind(&sub.language)
                    .bind(sub.time_ms)
                    .bind(sub.memory_bytes)
                    .bind(id)
                    .execute(&mut *conn)
                    .await?;
                    summary.updated += 1;
                }
            }
        }
    }
    Ok(summary)
}
