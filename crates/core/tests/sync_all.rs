//! The whole sync: accounts first, then the catalogue refresh, which never fails the sync.

use std::sync::Mutex;
use std::time::Duration;

use serde_json::json;
use tracker_core::accounts::add_account;
use tracker_core::sync::codeforces::Codeforces;
use tracker_core::sync::http::{Fetcher, HttpRequest, HttpResponse};
use tracker_core::sync::sync_all;
use tracker_core::{Error, Result, open_in_memory};

const CATALOGUE: &str = include_str!("fixtures/codeforces/problemset_problems.json");
const T0: i64 = 1_800_000_000;

/// One submission in the account's history; the catalogue is the fixture.
struct FakeApi {
    /// The endpoint of each request, in order.
    calls: Mutex<Vec<String>>,
    catalogue_fails: bool,
}

impl FakeApi {
    fn new(catalogue_fails: bool) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            catalogue_fails,
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Fetcher for &FakeApi {
    async fn get(&self, req: &HttpRequest) -> Result<HttpResponse> {
        let endpoint = req.url.rsplit('/').next().unwrap_or_default().to_owned();
        self.calls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(endpoint.clone());
        let body = match endpoint.as_str() {
            "user.status" => serde_json::to_vec(&json!({"status": "OK", "result": [{
                "id": 1,
                "contestId": 1950,
                "creationTimeSeconds": 1_700_000_001,
                "problem": {
                    "contestId": 1950,
                    "index": "A",
                    "name": "Stair, Peak, or Neither?",
                    "tags": []
                },
                "verdict": "OK",
                "programmingLanguage": "Java 21",
                "timeConsumedMillis": 15,
                "memoryConsumedBytes": 1024
            }]}))?,
            "problemset.problems" if self.catalogue_fails => {
                return Err(Error::Network("connection reset".into()));
            }
            "problemset.problems" => CATALOGUE.as_bytes().to_vec(),
            other => panic!("unexpected endpoint {other}"),
        };
        Ok(HttpResponse { status: 200, body })
    }
}

fn client(api: &FakeApi) -> Codeforces<&FakeApi> {
    Codeforces::with_base_url(api, "http://fake/api").with_spacing(Duration::ZERO, Duration::ZERO)
}

async fn catalogue_rows(pool: &tracker_core::Pool) -> Result<i64> {
    Ok(sqlx::query_scalar("SELECT COUNT(*) FROM problemset")
        .fetch_one(pool)
        .await?)
}

#[tokio::test]
async fn the_catalogue_refresh_runs_after_the_account_loop() {
    let pool = open_in_memory().await.unwrap();
    add_account(&pool, "codeforces", "someone").await.unwrap();
    let api = FakeApi::new(false);
    let mut progress = Vec::new();

    let outcome = sync_all(&pool, &client(&api), T0, |p| progress.push(p)).await;

    assert_eq!(api.calls(), ["user.status", "problemset.problems"]);
    assert_eq!(outcome, tracker_core::sync::SyncOutcome::default());
    assert_eq!(progress.last().map(|p| p.inserted), Some(1));
    assert!(catalogue_rows(&pool).await.unwrap() > 0);
}

#[tokio::test]
async fn the_catalogue_refresh_runs_with_no_accounts() {
    let pool = open_in_memory().await.unwrap();
    let api = FakeApi::new(false);

    let outcome = sync_all(&pool, &client(&api), T0, |_| {}).await;

    assert_eq!(api.calls(), ["problemset.problems"]);
    assert!(outcome.errors.is_empty() && outcome.warnings.is_empty());
    assert!(catalogue_rows(&pool).await.unwrap() > 0);
}

#[tokio::test]
async fn a_failed_refresh_is_a_warning_and_the_sync_result_stays() {
    let pool = open_in_memory().await.unwrap();
    add_account(&pool, "codeforces", "someone").await.unwrap();
    let api = FakeApi::new(true);

    let outcome = sync_all(&pool, &client(&api), T0, |_| {}).await;

    assert!(outcome.errors.is_empty());
    assert_eq!(outcome.warnings.len(), 1);
    assert!(outcome.warnings[0].starts_with("Problem list not refreshed"));
    let submissions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM submissions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(submissions, 1);
    assert_eq!(catalogue_rows(&pool).await.unwrap(), 0);
}
