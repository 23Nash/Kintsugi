//! Reviews: which problems are broken or repaired, and what to re-solve today.
//!
//! Nothing here is stored. Every read folds the submissions and the owner's
//! actions afresh, so a late sync or a changed rule is always reflected.

pub mod attempt;
pub mod queue;
pub mod schedule;
pub mod suggestions;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::insights::tags::topics_of_json;
use crate::practice::{Folder, folder_for_problem};
use crate::settings::{get_settings, track_failures_cutoff};
use crate::sync::codeforces::JUDGE as CODEFORCES;
use crate::time::{end_of_local_day, iso_from_unix};
use crate::tracker::Verdict;
use crate::{Error, Pool, Result};
use attempt::{Outcome, Sub, attempts};
use queue::{Candidate, build_queue};
use schedule::{Event, Review, State, fold};
use suggestions::{Suggestion, catalogue_fetched_at, suggestions};

/// A problem's status as the UI shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProblemStatus {
    /// Only compile errors or pending submissions so far.
    Attempted,
    /// Solved and never failed.
    Solved,
    Broken,
    Repaired,
    Mastered,
    Retired,
}

impl ProblemStatus {
    fn of(review: &Review) -> Self {
        if review.retired {
            return ProblemStatus::Retired;
        }
        match review.state {
            State::Broken => ProblemStatus::Broken,
            State::Repaired => ProblemStatus::Repaired,
            State::Mastered => ProblemStatus::Mastered,
            State::Untracked if review.solved => ProblemStatus::Solved,
            State::Untracked => ProblemStatus::Attempted,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemSummary {
    pub id: i64,
    pub judge: String,
    pub external_id: String,
    pub name: String,
    pub url: Option<String>,
    pub rating: Option<i64>,
    pub status: ProblemStatus,
    /// Ever repaired, even if broken again since (it stays gold in history).
    pub ever_repaired: bool,
    pub submissions: i64,
    pub last_submitted_at: Option<String>,
    pub due_at: Option<String>,
    /// 1-based review number on the ladder, while one is scheduled.
    pub review_step: Option<usize>,
    /// Topics from the catalogue tags, sorted. Empty off the catalogue.
    pub topics: Vec<String>,
}

/// One submission on a problem's detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionRow {
    pub id: i64,
    pub verdict: Verdict,
    pub raw_verdict: Option<String>,
    pub language: Option<String>,
    pub submitted_at: String,
    pub time_ms: Option<i64>,
    pub memory_bytes: Option<i64>,
}

/// A problem's summary and every submission on it, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemDetail {
    pub problem: ProblemSummary,
    pub submissions: Vec<SubmissionRow>,
    /// The owner's own actions, newest first.
    pub actions: Vec<ActionRow>,
    /// The Solution folder for this problem, if the owner started one.
    pub folder: Option<Folder>,
}

/// One owner action on a problem's detail. "I read the editorial" is a
/// `failed` action with reason `editorial`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionRow {
    pub kind: String,
    pub reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayQueue {
    pub items: Vec<ProblemSummary>,
    /// Due today but over the daily cap.
    pub more: usize,
    pub done_today: usize,
    pub daily_cap: i64,
    /// Not part of the queue or the cap; shown after it.
    pub suggestions: Vec<Suggestion>,
    /// When the problem list was last fetched; `None` if never.
    pub catalogue_fetched_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OwnerAction {
    Solved,
    Failed,
    Skip,
    Unskip,
    /// Until the end of the owner's local day.
    Snooze,
    /// "I read the editorial": stored as `failed` with reason `editorial`.
    Editorial,
}

impl OwnerAction {
    fn reason(self) -> Option<&'static str> {
        (self == OwnerAction::Editorial).then_some("editorial")
    }

    fn as_str(self) -> &'static str {
        match self {
            OwnerAction::Solved => "solved",
            OwnerAction::Failed | OwnerAction::Editorial => "failed",
            OwnerAction::Skip => "skip",
            OwnerAction::Unskip => "unskip",
            OwnerAction::Snooze => "snooze",
        }
    }
}

/// Folds every problem that has submissions or actions.
async fn folds(pool: &Pool) -> Result<HashMap<i64, Review>> {
    let settings = get_settings(pool).await?;
    let cutoff = track_failures_cutoff(pool).await?;
    let subs: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT problem_id, unixepoch(submitted_at), verdict FROM submissions
         ORDER BY problem_id, submitted_at, id",
    )
    .fetch_all(pool)
    .await?;
    let actions: Vec<(i64, String, Option<i64>, i64)> = sqlx::query_as(
        "SELECT problem_id, kind, unixepoch(until_at), unixepoch(created_at) FROM owner_actions
         ORDER BY problem_id, created_at, id",
    )
    .fetch_all(pool)
    .await?;

    let mut by_problem: HashMap<i64, Vec<Sub>> = HashMap::new();
    for (problem_id, at, verdict) in subs {
        by_problem.entry(problem_id).or_default().push(Sub {
            at,
            class: Verdict::from_db(&verdict)?.class(),
        });
    }
    let mut events: HashMap<i64, Vec<(i64, Event)>> = HashMap::new();
    let threshold = u32::try_from(settings.struggle_threshold).unwrap_or(2);
    for (problem_id, list) in by_problem {
        let entry = events.entry(problem_id).or_default();
        for a in attempts(&list, settings.session_gap_secs, threshold) {
            let old = cutoff.is_some_and(|c| a.at < c);
            entry.push((
                a.at,
                match a.outcome {
                    Outcome::Failed if old => Event::History { solved: false },
                    Outcome::Struggled if old => Event::History { solved: true },
                    outcome => Event::Attempt(outcome),
                },
            ));
        }
    }
    for (problem_id, kind, until, at) in actions {
        let event = match (kind.as_str(), until) {
            ("solved", _) => Event::Solved,
            ("failed", _) => Event::Failed,
            ("skip", _) => Event::Skip,
            ("unskip", _) => Event::Unskip,
            ("snooze", Some(until)) => Event::Snooze(until),
            _ => {
                return Err(Error::Validation {
                    message: format!("unknown owner action {kind:?}"),
                    field: None,
                });
            }
        };
        events.entry(problem_id).or_default().push((at, event));
    }
    Ok(events
        .into_iter()
        .map(|(id, mut list)| {
            // Stable: at the same second, synced attempts come before actions.
            list.sort_by_key(|(at, _)| *at);
            (id, fold(&list))
        })
        .collect())
}

type ProblemRow = (
    i64,
    String,
    String,
    String,
    Option<String>,
    Option<i64>,
    i64,
    Option<String>,
    Option<String>,
);

fn summary(row: ProblemRow, review: Option<&Review>) -> ProblemSummary {
    let (id, judge, external_id, name, url, rating, submissions, last_submitted_at, tags) = row;
    let fallback = Review::default();
    let review = review.unwrap_or(&fallback);
    let scheduled = matches!(review.state, State::Broken | State::Repaired) && !review.retired;
    let topics = tags
        .filter(|_| judge == CODEFORCES)
        .map(|json| topics_of_json(&json))
        .unwrap_or_default();
    ProblemSummary {
        id,
        judge,
        external_id,
        name,
        url,
        rating,
        status: ProblemStatus::of(review),
        ever_repaired: review.repaired_at.is_some(),
        submissions,
        last_submitted_at,
        due_at: review.due.filter(|_| scheduled).map(iso_from_unix),
        review_step: scheduled.then_some(review.step + 1),
        topics,
    }
}

async fn problem_rows(pool: &Pool) -> Result<Vec<ProblemRow>> {
    Ok(sqlx::query_as(
        "SELECT p.id, p.judge, p.external_id, p.name, p.url, p.rating,
                COUNT(s.id), MAX(s.submitted_at), ps.tags
         FROM problems p LEFT JOIN submissions s ON s.problem_id = p.id
         LEFT JOIN problemset ps ON ps.judge = p.judge AND ps.external_id = p.external_id
         GROUP BY p.id ORDER BY MAX(s.submitted_at) DESC, p.id DESC",
    )
    .fetch_all(pool)
    .await?)
}

/// Every problem, most recently submitted first, with its status.
pub async fn list_problems(pool: &Pool) -> Result<Vec<ProblemSummary>> {
    let reviews = folds(pool).await?;
    Ok(problem_rows(pool)
        .await?
        .into_iter()
        .map(|row| {
            let review = reviews.get(&row.0);
            summary(row, review)
        })
        .collect())
}

type SubmissionDbRow = (
    i64,
    String,
    Option<String>,
    Option<String>,
    String,
    Option<i64>,
    Option<i64>,
);

/// One problem with its status and every submission, newest first.
/// A missing id is `NotFound`.
pub async fn get_problem(pool: &Pool, id: i64) -> Result<ProblemDetail> {
    let row: ProblemRow = sqlx::query_as(
        "SELECT p.id, p.judge, p.external_id, p.name, p.url, p.rating,
                COUNT(s.id), MAX(s.submitted_at), ps.tags
         FROM problems p LEFT JOIN submissions s ON s.problem_id = p.id
         LEFT JOIN problemset ps ON ps.judge = p.judge AND ps.external_id = p.external_id
         WHERE p.id = ?
         GROUP BY p.id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or(Error::NotFound)?;
    let reviews = folds(pool).await?;
    let problem = summary(row, reviews.get(&id));

    let rows: Vec<SubmissionDbRow> = sqlx::query_as(
        "SELECT id, verdict, raw_verdict, language, submitted_at, time_ms, memory_bytes
         FROM submissions WHERE problem_id = ?
         ORDER BY submitted_at DESC, id DESC",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let submissions = rows
        .into_iter()
        .map(
            |(id, verdict, raw_verdict, language, submitted_at, time_ms, memory_bytes)| {
                Ok(SubmissionRow {
                    id,
                    verdict: Verdict::from_db(&verdict)?,
                    raw_verdict,
                    language,
                    submitted_at,
                    time_ms,
                    memory_bytes,
                })
            },
        )
        .collect::<Result<Vec<_>>>()?;
    let actions = sqlx::query_as::<_, (String, Option<String>, String)>(
        "SELECT kind, reason, created_at FROM owner_actions
         WHERE problem_id = ? ORDER BY created_at DESC, id DESC",
    )
    .bind(id)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|(kind, reason, created_at)| ActionRow {
        kind,
        reason,
        created_at,
    })
    .collect();
    let folder = folder_for_problem(pool, &problem.judge, &problem.external_id).await?;
    Ok(ProblemDetail {
        problem,
        submissions,
        actions,
        folder,
    })
}

/// Today's reviews for an owner `utc_offset_secs` east of UTC.
pub async fn today_queue(pool: &Pool, now: i64, utc_offset_secs: i32) -> Result<TodayQueue> {
    let settings = get_settings(pool).await?;
    let reviews = folds(pool).await?;
    let candidates: Vec<Candidate<'_>> = reviews
        .iter()
        .map(|(&problem_id, review)| Candidate { problem_id, review })
        .collect();
    let cap = usize::try_from(settings.daily_cap).unwrap_or(0);
    let queue = build_queue(&candidates, now, utc_offset_secs, cap);

    let mut rows: HashMap<i64, ProblemRow> = problem_rows(pool)
        .await?
        .into_iter()
        .map(|r| (r.0, r))
        .collect();
    let items = queue
        .picked
        .iter()
        .filter_map(|id| rows.remove(id).map(|row| summary(row, reviews.get(id))))
        .collect();
    Ok(TodayQueue {
        items,
        more: queue.more,
        done_today: queue.done_today,
        daily_cap: settings.daily_cap,
        suggestions: suggestions(pool).await?,
        catalogue_fetched_at: catalogue_fetched_at(pool).await?,
    })
}

/// Appends an owner action at `now`. Snooze lasts to the end of the local day.
pub async fn record_action(
    pool: &Pool,
    problem_id: i64,
    action: OwnerAction,
    now: i64,
    utc_offset_secs: i32,
) -> Result<()> {
    let until = (action == OwnerAction::Snooze).then(|| end_of_local_day(now, utc_offset_secs));
    sqlx::query(
        "INSERT INTO owner_actions (problem_id, kind, reason, until_at, created_at)
         VALUES (?, ?, ?, strftime('%Y-%m-%dT%H:%M:%fZ', ?, 'unixepoch'),
                 strftime('%Y-%m-%dT%H:%M:%fZ', ?, 'unixepoch'))",
    )
    .bind(problem_id)
    .bind(action.as_str())
    .bind(action.reason())
    .bind(until)
    .bind(now)
    .execute(pool)
    .await
    .map_err(|e| match e.as_database_error() {
        Some(db) if db.is_foreign_key_violation() => Error::NotFound,
        _ => Error::Database(e),
    })?;
    Ok(())
}
