//! Codeforces API client: response types, parsing, rate limiting and retries.
//!
//! Shapes checked against the live API on 2026-11-30; see
//! `crates/core/tests/fixtures/codeforces/README.md`.

use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::http::{Fetcher, HttpRequest};
use super::limiter::Limiter;
use crate::tracker::{ImportedSubmission, NewProblem, Verdict};
use crate::{Error, Result};

pub const JUDGE: &str = "codeforces";
const BASE_URL: &str = "https://codeforces.com/api";
/// The API allows one call every 2 seconds; a little slack avoids edge hits.
const MIN_INTERVAL: Duration = Duration::from_millis(2100);
/// First wait before a retry after the judge says to slow down; it doubles
/// for each of the 3 retries (4, 8, 16 s).
const FIRST_BACKOFF: Duration = Duration::from_secs(4);
const RETRIES: u32 = 3;
/// Contest ids from here up are gym contests, which live under /gym/.
const FIRST_GYM_CONTEST: i64 = 100_000;

#[derive(Debug, Deserialize)]
#[serde(tag = "status")]
enum Envelope<T> {
    #[serde(rename = "OK")]
    Ok { result: T },
    #[serde(rename = "FAILED")]
    Failed { comment: String },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfProblem {
    pub contest_id: Option<i64>,
    pub problemset_name: Option<String>,
    pub index: String,
    pub name: String,
    pub rating: Option<i64>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfSubmission {
    pub id: i64,
    pub creation_time_seconds: i64,
    pub problem: CfProblem,
    pub programming_language: Option<String>,
    pub verdict: Option<String>,
    pub time_consumed_millis: Option<i64>,
    pub memory_consumed_bytes: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct CfUser {
    handle: String,
}

impl CfProblem {
    fn to_new_problem(&self) -> NewProblem {
        let group = match (self.contest_id, &self.problemset_name) {
            (Some(id), _) => id.to_string(),
            (None, Some(name)) => name.clone(),
            (None, None) => "unknown".to_owned(),
        };
        let url = self.contest_id.map(|id| {
            let section = if id >= FIRST_GYM_CONTEST {
                "gym"
            } else {
                "contest"
            };
            format!(
                "https://codeforces.com/{section}/{id}/problem/{}",
                self.index
            )
        });
        NewProblem {
            judge: JUDGE.to_owned(),
            external_id: format!("{group}/{}", self.index),
            name: self.name.clone(),
            url,
            rating: self.rating,
            contest_id: self.contest_id.map(|id| id.to_string()),
            problem_index: Some(self.index.clone()),
        }
    }
}

impl CfSubmission {
    /// Every submission counts, gym and virtual included (ADR 0003).
    pub fn to_imported(&self) -> ImportedSubmission {
        ImportedSubmission {
            external_id: self.id.to_string(),
            problem: self.problem.to_new_problem(),
            verdict: Verdict::from_codeforces(self.verdict.as_deref()),
            raw_verdict: self.verdict.clone(),
            language: self.programming_language.clone(),
            submitted_at: self.creation_time_seconds,
            time_ms: self.time_consumed_millis,
            memory_bytes: self.memory_consumed_bytes,
        }
    }

    pub fn is_pending(&self) -> bool {
        Verdict::from_codeforces(self.verdict.as_deref()) == Verdict::Pending
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProblemsetResult {
    problems: Vec<CfProblem>,
    problem_statistics: Vec<CfProblemStat>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CfProblemStat {
    contest_id: Option<i64>,
    index: String,
    solved_count: Option<i64>,
}

/// One problem of the judge's catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueProblem {
    pub external_id: String,
    pub contest_id: i64,
    pub index: String,
    pub name: String,
    pub rating: Option<i64>,
    pub solved_count: i64,
    pub tags: Vec<String>,
}

impl ProblemsetResult {
    /// Joins statistics to problems on `(contestId, index)`. Problems without
    /// a contest id have no `{contestId}/{index}` key and are dropped.
    fn into_catalogue(self) -> Vec<CatalogueProblem> {
        let solved: std::collections::HashMap<(i64, &str), i64> = self
            .problem_statistics
            .iter()
            .filter_map(|s| Some(((s.contest_id?, s.index.as_str()), s.solved_count?)))
            .collect();
        self.problems
            .iter()
            .filter_map(|p| {
                let contest_id = p.contest_id?;
                Some(CatalogueProblem {
                    external_id: format!("{contest_id}/{}", p.index),
                    contest_id,
                    index: p.index.clone(),
                    name: p.name.clone(),
                    rating: p.rating,
                    solved_count: solved
                        .get(&(contest_id, p.index.as_str()))
                        .copied()
                        .unwrap_or(0),
                    tags: p.tags.clone(),
                })
            })
            .collect()
    }
}

/// What one response means.
#[derive(Debug)]
enum Reply<T> {
    Ok(T),
    /// Slow down and try again: 429, 503, "Call limit exceeded", an HTML page.
    Retry,
    Failed(Error),
}

fn read_reply<T: DeserializeOwned>(status: u16, body: &[u8]) -> Reply<T> {
    if status == 429 || status == 503 {
        return Reply::Retry;
    }
    match serde_json::from_slice::<Envelope<T>>(body) {
        Ok(Envelope::Ok { result }) => Reply::Ok(result),
        Ok(Envelope::Failed { comment }) if comment.contains("Call limit exceeded") => Reply::Retry,
        Ok(Envelope::Failed { comment }) => {
            Reply::Failed(Error::Upstream(format!("Codeforces: {comment}")))
        }
        Err(_) if body.trim_ascii_start().starts_with(b"<") => Reply::Retry,
        Err(e) => Reply::Failed(Error::Upstream(format!(
            "Codeforces sent a response we can't read (HTTP {status}): {e}"
        ))),
    }
}

/// A Codeforces API client over any [`Fetcher`].
#[derive(Debug)]
pub struct Codeforces<F> {
    fetcher: F,
    limiter: Limiter,
    first_backoff: Duration,
    base_url: String,
}

impl<F: Fetcher> Codeforces<F> {
    pub fn new(fetcher: F) -> Self {
        Self::with_base_url(fetcher, BASE_URL)
    }

    pub fn with_base_url(fetcher: F, base_url: &str) -> Self {
        Self {
            fetcher,
            limiter: Limiter::new(MIN_INTERVAL),
            first_backoff: FIRST_BACKOFF,
            base_url: base_url.trim_end_matches('/').to_owned(),
        }
    }

    /// Changes the call spacing and first backoff. Tests use zero for both.
    pub fn with_spacing(mut self, interval: Duration, first_backoff: Duration) -> Self {
        self.limiter = Limiter::new(interval);
        self.first_backoff = first_backoff;
        self
    }

    async fn call<T: DeserializeOwned>(&self, method: &str, query: &[(&str, String)]) -> Result<T> {
        let request = HttpRequest {
            url: format!("{}/{method}", self.base_url),
            query: query
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect(),
        };
        for attempt in 0..=RETRIES {
            self.limiter.wait().await;
            let response = self.fetcher.get(&request).await?;
            match read_reply(response.status, &response.body) {
                Reply::Ok(result) => return Ok(result),
                Reply::Failed(error) => return Err(error),
                Reply::Retry if attempt < RETRIES => {
                    tokio::time::sleep(self.first_backoff * 2u32.pow(attempt)).await;
                }
                Reply::Retry => {}
            }
        }
        Err(Error::RateLimited)
    }

    /// Checks a handle exists and returns the judge's spelling of it.
    pub async fn canonical_handle(&self, handle: &str) -> Result<String> {
        let handle = handle.trim();
        let not_found = || Error::Validation {
            message: format!("Codeforces has no user {handle:?}"),
            field: Some("handle".into()),
        };
        if handle.is_empty() || handle.contains([';', ' ']) {
            return Err(not_found());
        }
        match self
            .call::<Vec<CfUser>>("user.info", &[("handles", handle.to_owned())])
            .await
        {
            Ok(users) => users
                .into_iter()
                .next()
                .map(|u| u.handle)
                .ok_or_else(not_found),
            Err(Error::Upstream(message)) if message.contains("not found") => Err(not_found()),
            Err(other) => Err(other),
        }
    }

    /// The whole problem catalogue in one call.
    pub async fn problemset(&self) -> Result<Vec<CatalogueProblem>> {
        Ok(self
            .call::<ProblemsetResult>("problemset.problems", &[])
            .await?
            .into_catalogue())
    }

    /// One page of a user's submissions, newest first. `from` is 1-based.
    pub async fn user_status(
        &self,
        handle: &str,
        from: u32,
        count: u32,
    ) -> Result<Vec<CfSubmission>> {
        self.call(
            "user.status",
            &[
                ("handle", handle.to_owned()),
                ("from", from.to_string()),
                ("count", count.to_string()),
            ],
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECENT: &str = include_str!("../../tests/fixtures/codeforces/user_status_recent.json");
    const RATED: &str = include_str!("../../tests/fixtures/codeforces/user_status_rated.json");
    const EDGE: &str = include_str!("../../tests/fixtures/codeforces/user_status_edge_cases.json");
    const NOT_FOUND: &str =
        include_str!("../../tests/fixtures/codeforces/user_status_not_found.json");
    const CALL_LIMIT: &str = include_str!("../../tests/fixtures/codeforces/call_limit.json");
    const HTML: &str = include_str!("../../tests/fixtures/codeforces/html_error.html");

    fn parse(body: &str) -> Vec<CfSubmission> {
        match read_reply::<Vec<CfSubmission>>(200, body.as_bytes()) {
            Reply::Ok(subs) => subs,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn parses_a_real_page_newest_first() {
        let subs = parse(RECENT);
        assert_eq!(subs.len(), 3);
        assert!(subs.windows(2).all(|w| w[0].id > w[1].id));
        let first = subs[0].to_imported();
        assert_eq!(first.external_id, "397765878");
        assert_eq!(first.verdict, Verdict::Accepted);
        assert_eq!(first.raw_verdict.as_deref(), Some("OK"));
        assert_eq!(first.submitted_at, 1_794_066_910);
        assert_eq!(first.problem.external_id, "2279/E");
        assert_eq!(first.problem.name, "Save Me!");
        assert_eq!(
            first.problem.url.as_deref(),
            Some("https://codeforces.com/contest/2279/problem/E")
        );
        assert_eq!(first.problem.rating, None);
        assert_eq!(subs[1].to_imported().verdict, Verdict::Wrong);
    }

    #[test]
    fn reads_problem_ratings() {
        let ratings: Vec<Option<i64>> = parse(RATED)
            .iter()
            .map(|s| s.to_imported().problem.rating)
            .collect();
        assert_eq!(ratings, [Some(2600), Some(2100), Some(2100), Some(2000)]);
    }

    #[test]
    fn edge_cases_unknown_verdict_gym_and_pending() {
        let subs = parse(EDGE);
        assert_eq!(subs[0].to_imported().verdict, Verdict::Other);
        let gym = subs[1].to_imported();
        assert_eq!(
            gym.problem.url.as_deref(),
            Some("https://codeforces.com/gym/104000/problem/B")
        );
        assert!(subs[2].is_pending());
        assert_eq!(subs[2].to_imported().raw_verdict, None);
        assert!(!subs[0].is_pending());
    }

    #[test]
    fn failed_envelope_is_an_upstream_error() {
        match read_reply::<Vec<CfSubmission>>(400, NOT_FOUND.as_bytes()) {
            Reply::Failed(Error::Upstream(message)) => assert!(message.contains("not found")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn slow_down_signals_are_retried() {
        for (status, body) in [(200, CALL_LIMIT), (503, ""), (429, ""), (200, HTML)] {
            assert!(
                matches!(
                    read_reply::<Vec<CfSubmission>>(status, body.as_bytes()),
                    Reply::Retry
                ),
                "{status} {body}"
            );
        }
    }

    /// Serves `bodies` in order, then the last one forever.
    struct Scripted {
        bodies: std::sync::Mutex<Vec<&'static str>>,
        calls: std::sync::atomic::AtomicU32,
    }

    impl Fetcher for Scripted {
        async fn get(&self, _: &HttpRequest) -> Result<super::super::http::HttpResponse> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut bodies = self
                .bodies
                .lock()
                .map_err(|_| Error::Network("poisoned".into()))?;
            let body = if bodies.len() > 1 {
                bodies.remove(0)
            } else {
                bodies[0]
            };
            Ok(super::super::http::HttpResponse {
                status: 200,
                body: body.as_bytes().to_vec(),
            })
        }
    }

    fn scripted(bodies: Vec<&'static str>) -> Codeforces<Scripted> {
        Codeforces::new(Scripted {
            bodies: std::sync::Mutex::new(bodies),
            calls: std::sync::atomic::AtomicU32::new(0),
        })
    }

    #[tokio::test(start_paused = true)]
    async fn backs_off_4_then_8_seconds_and_then_succeeds() {
        let client = scripted(vec![CALL_LIMIT, CALL_LIMIT, RECENT]);
        let start = tokio::time::Instant::now();

        let subs = client.user_status("tourist", 1, 3).await.unwrap();

        assert_eq!(subs.len(), 3);
        // Two backoffs (4 s, 8 s); each is longer than the 2.1 s spacing.
        assert_eq!(start.elapsed(), Duration::from_secs(12));
        assert_eq!(
            client
                .fetcher
                .calls
                .load(std::sync::atomic::Ordering::SeqCst),
            3
        );
    }

    #[tokio::test(start_paused = true)]
    async fn gives_up_as_rate_limited_after_three_retries() {
        let client = scripted(vec![CALL_LIMIT]);

        let err = client.user_status("tourist", 1, 3).await.unwrap_err();

        assert!(matches!(err, Error::RateLimited), "{err:?}");
        assert_eq!(
            client
                .fetcher
                .calls
                .load(std::sync::atomic::Ordering::SeqCst),
            4
        );
    }

    #[tokio::test(start_paused = true)]
    async fn canonical_handle_uses_the_judge_spelling_and_maps_not_found() {
        let ok = scripted(vec![include_str!(
            "../../tests/fixtures/codeforces/user_info.json"
        )]);
        assert_eq!(ok.canonical_handle(" TOURIST ").await.unwrap(), "tourist");

        let missing = scripted(vec![include_str!(
            "../../tests/fixtures/codeforces/user_info_not_found.json"
        )]);
        match missing.canonical_handle("NoSuchHandleXyz123").await {
            Err(Error::Validation { field, .. }) => assert_eq!(field.as_deref(), Some("handle")),
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            missing.canonical_handle("two words").await,
            Err(Error::Validation { .. })
        ));
    }

    #[test]
    fn unreadable_json_is_an_upstream_error() {
        assert!(matches!(
            read_reply::<Vec<CfSubmission>>(200, b"{\"status\":\"OK\"}"),
            Reply::Failed(Error::Upstream(_))
        ));
    }
}
