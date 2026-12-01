//! Sync against a fake Codeforces API that pages through an in-memory history.

use std::sync::Mutex;
use std::time::Duration;

use serde_json::json;
use tracker_core::accounts::{add_account, get_account};
use tracker_core::sync::codeforces::Codeforces;
use tracker_core::sync::http::{Fetcher, HttpRequest, HttpResponse};
use tracker_core::sync::sync_codeforces_account;
use tracker_core::{Error, Pool, Result, open_in_memory};

/// One fake submission: (id, verdict). `None` is still judging.
type Fake = (i64, Option<&'static str>);

struct FakeApi {
    /// Newest first, like the real API.
    history: Mutex<Vec<Fake>>,
    /// Pages (by `from`) that fail with a network error.
    failing_from: Mutex<Vec<u32>>,
    requests: Mutex<Vec<(u32, u32)>>,
}

impl FakeApi {
    fn new(history: Vec<Fake>) -> Self {
        Self {
            history: Mutex::new(history),
            failing_from: Mutex::new(Vec::new()),
            requests: Mutex::new(Vec::new()),
        }
    }

    fn requests(&self) -> Vec<(u32, u32)> {
        std::mem::take(&mut *lock(&self.requests))
    }
}

/// Locks a test mutex; a poisoned one still holds usable data.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

fn param(req: &HttpRequest, key: &str) -> u32 {
    req.query
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0)
}

fn submission((id, verdict): Fake) -> serde_json::Value {
    let mut sub = json!({
        "id": id,
        "contestId": 1950,
        "creationTimeSeconds": 1_700_000_000 + id,
        "problem": {
            "contestId": 1950,
            "index": format!("P{}", id % 7),
            "name": format!("Problem {}", id % 7),
            "tags": []
        },
        "programmingLanguage": "C++23",
        "timeConsumedMillis": 15,
        "memoryConsumedBytes": 1024
    });
    if let Some(v) = verdict {
        sub["verdict"] = json!(v);
    }
    sub
}

impl Fetcher for &FakeApi {
    async fn get(&self, req: &HttpRequest) -> Result<HttpResponse> {
        assert!(req.url.ends_with("/user.status"), "{}", req.url);
        let (from, count) = (param(req, "from"), param(req, "count"));
        lock(&self.requests).push((from, count));
        if lock(&self.failing_from).contains(&from) {
            return Err(Error::Network("connection reset".into()));
        }
        let history = lock(&self.history);
        let page: Vec<_> = history
            .iter()
            .skip(from as usize - 1)
            .take(count as usize)
            .copied()
            .map(submission)
            .collect();
        let body = json!({"status": "OK", "result": page});
        Ok(HttpResponse {
            status: 200,
            body: serde_json::to_vec(&body)?,
        })
    }
}

fn history(newest: i64, oldest: i64) -> Vec<Fake> {
    (oldest..=newest).rev().map(|id| (id, Some("OK"))).collect()
}

fn client(api: &FakeApi) -> Codeforces<&FakeApi> {
    Codeforces::with_base_url(api, "http://fake/api").with_spacing(Duration::ZERO, Duration::ZERO)
}

async fn setup() -> Result<(Pool, i64)> {
    let pool = open_in_memory().await?;
    let account = add_account(&pool, "codeforces", "someone").await?;
    Ok((pool, account.id))
}

async fn count(pool: &Pool, sql: &'static str) -> Result<i64> {
    Ok(sqlx::query_scalar(sql).fetch_one(pool).await?)
}

async fn cursor(pool: &Pool, account: i64) -> Result<Option<i64>> {
    Ok(
        sqlx::query_scalar("SELECT cursor_id FROM sync_state WHERE account_id = ?")
            .bind(account)
            .fetch_one(pool)
            .await?,
    )
}

#[tokio::test]
async fn first_sync_downloads_the_whole_history_in_pages_of_500() {
    let (pool, account) = setup().await.unwrap();
    let api = FakeApi::new(history(1200, 1));
    let mut progress = Vec::new();

    let summary = sync_codeforces_account(&pool, &client(&api), account, |p| progress.push(p))
        .await
        .unwrap();

    assert_eq!(api.requests(), [(1, 500), (501, 500), (1001, 500)]);
    assert_eq!(summary.inserted, 1200);
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM submissions")
            .await
            .unwrap(),
        1200
    );
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM problems").await.unwrap(),
        7
    );
    assert_eq!(cursor(&pool, account).await.unwrap(), Some(1200));
    assert_eq!(
        progress.last().map(|p| (p.fetched, p.inserted)),
        Some((1200, 1200))
    );
    let account = get_account(&pool, account).await.unwrap();
    assert!(account.last_success_at.is_some());
    assert_eq!(account.last_error, None);
}

#[tokio::test]
async fn syncing_twice_adds_nothing_the_second_time() {
    let (pool, account) = setup().await.unwrap();
    let api = FakeApi::new(history(250, 1));
    let cf = client(&api);
    sync_codeforces_account(&pool, &cf, account, |_| {})
        .await
        .unwrap();
    api.requests();

    let again = sync_codeforces_account(&pool, &cf, account, |_| {})
        .await
        .unwrap();

    assert_eq!(again.inserted, 0);
    assert_eq!(again.updated, 0);
    assert_eq!(api.requests(), [(1, 100)]);
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM submissions")
            .await
            .unwrap(),
        250
    );
}

#[tokio::test]
async fn later_syncs_fetch_until_they_reach_the_cursor() {
    let (pool, account) = setup().await.unwrap();
    let api = FakeApi::new(history(1000, 1));
    let cf = client(&api);
    sync_codeforces_account(&pool, &cf, account, |_| {})
        .await
        .unwrap();
    api.requests();
    *lock(&api.history) = history(1150, 1);

    let summary = sync_codeforces_account(&pool, &cf, account, |_| {})
        .await
        .unwrap();

    assert_eq!(summary.inserted, 150);
    assert_eq!(api.requests(), [(1, 100), (101, 100)]);
    assert_eq!(cursor(&pool, account).await.unwrap(), Some(1150));
}

#[tokio::test]
async fn a_pending_verdict_is_fetched_again_until_final() {
    let (pool, account) = setup().await.unwrap();
    let mut h = history(300, 1);
    h[0] = (300, None);
    let api = FakeApi::new(h);
    let cf = client(&api);
    sync_codeforces_account(&pool, &cf, account, |_| {})
        .await
        .unwrap();
    assert_eq!(cursor(&pool, account).await.unwrap(), Some(299));

    lock(&api.history)[0] = (300, Some("WRONG_ANSWER"));
    let summary = sync_codeforces_account(&pool, &cf, account, |_| {})
        .await
        .unwrap();

    assert_eq!(summary.updated, 1);
    assert_eq!(cursor(&pool, account).await.unwrap(), Some(300));
    let verdict: String =
        sqlx::query_scalar("SELECT verdict FROM submissions WHERE external_id = '300'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(verdict, "wrong");
}

#[tokio::test]
async fn a_failed_first_sync_keeps_its_pages_records_the_error_and_resumes() {
    let (pool, account) = setup().await.unwrap();
    let api = FakeApi::new(history(1200, 1));
    lock(&api.failing_from).push(501);
    let cf = client(&api);

    let err = sync_codeforces_account(&pool, &cf, account, |_| {})
        .await
        .unwrap_err();

    assert!(matches!(err, Error::Network(_)), "{err:?}");
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM submissions")
            .await
            .unwrap(),
        500
    );
    assert_eq!(cursor(&pool, account).await.unwrap(), None);
    let failed = get_account(&pool, account).await.unwrap();
    assert!(failed.last_error.unwrap().contains("connection reset"));
    assert_eq!(failed.last_success_at, None);

    lock(&api.failing_from).clear();
    api.requests();
    let summary = sync_codeforces_account(&pool, &cf, account, |_| {})
        .await
        .unwrap();

    assert_eq!(api.requests(), [(1, 500), (501, 500), (1001, 500)]);
    assert_eq!((summary.inserted, summary.unchanged), (700, 500));
    assert_eq!(cursor(&pool, account).await.unwrap(), Some(1200));
    assert_eq!(get_account(&pool, account).await.unwrap().last_error, None);
}

#[tokio::test]
async fn an_empty_history_completes_with_no_cursor() {
    let (pool, account) = setup().await.unwrap();
    let api = FakeApi::new(Vec::new());

    let summary = sync_codeforces_account(&pool, &client(&api), account, |_| {})
        .await
        .unwrap();

    assert_eq!(summary.inserted, 0);
    assert_eq!(cursor(&pool, account).await.unwrap(), None);
    assert!(
        get_account(&pool, account)
            .await
            .unwrap()
            .last_success_at
            .is_some()
    );
}
