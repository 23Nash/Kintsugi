//! The Codeforces catalogue refresh against a fake fetcher serving a saved response.

use std::sync::Mutex;
use std::time::Duration;

use tracker_core::sync::codeforces::Codeforces;
use tracker_core::sync::http::{Fetcher, HttpRequest, HttpResponse};
use tracker_core::sync::problemset::{Refresh, refresh_problemset};
use tracker_core::tracker::{ImportedSubmission, NewProblem, Verdict, import_submissions};
use tracker_core::{Error, Pool, Result, open_in_memory};

const FIXTURE: &str = include_str!("fixtures/codeforces/problemset_problems.json");
const HOUR: i64 = 3600;
const T0: i64 = 1_800_000_000;

/// Serves the fixture, or a network error while `fail` is set; counts calls.
struct FakeApi {
    fail: Mutex<bool>,
    calls: Mutex<u32>,
}

/// Locks a test mutex; a poisoned one still holds usable data.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl FakeApi {
    fn new() -> Self {
        Self {
            fail: Mutex::new(false),
            calls: Mutex::new(0),
        }
    }

    fn set_failing(&self, fail: bool) {
        *lock(&self.fail) = fail;
    }

    fn calls(&self) -> u32 {
        *lock(&self.calls)
    }
}

impl Fetcher for &FakeApi {
    async fn get(&self, req: &HttpRequest) -> Result<HttpResponse> {
        assert!(req.url.ends_with("/problemset.problems"), "{}", req.url);
        *lock(&self.calls) += 1;
        if *lock(&self.fail) {
            return Err(Error::Network("connection reset".into()));
        }
        Ok(HttpResponse {
            status: 200,
            body: FIXTURE.as_bytes().to_vec(),
        })
    }
}

fn client(api: &FakeApi) -> Codeforces<&FakeApi> {
    Codeforces::with_base_url(api, "http://fake/api").with_spacing(Duration::ZERO, Duration::ZERO)
}

async fn count(pool: &Pool, sql: &'static str) -> Result<i64> {
    Ok(sqlx::query_scalar(sql).fetch_one(pool).await?)
}

async fn rating(pool: &Pool, external_id: &str) -> Result<Option<i64>> {
    Ok(
        sqlx::query_scalar("SELECT rating FROM problems WHERE external_id = ?")
            .bind(external_id)
            .fetch_one(pool)
            .await?,
    )
}

async fn synced(pool: &Pool, external_id: &str, rating: Option<i64>) -> Result<()> {
    let sub = ImportedSubmission {
        external_id: format!("s-{external_id}"),
        problem: NewProblem {
            judge: "codeforces".into(),
            external_id: external_id.into(),
            name: "Synced".into(),
            url: None,
            rating,
            contest_id: None,
            problem_index: None,
        },
        verdict: Verdict::Wrong,
        raw_verdict: None,
        language: None,
        submitted_at: T0,
        time_ms: None,
        memory_bytes: None,
    };
    import_submissions(pool, "codeforces", &[sub]).await?;
    Ok(())
}

#[tokio::test]
async fn stores_the_catalogue_with_solved_counts_and_raw_tags() {
    let pool = open_in_memory().await.unwrap();
    let api = FakeApi::new();

    let result = refresh_problemset(&pool, &client(&api), T0).await.unwrap();

    assert_eq!(result, Refresh::Fetched(5));
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM problemset")
            .await
            .unwrap(),
        5
    );
    let (name, rating, solved, tags): (String, Option<i64>, i64, String) = sqlx::query_as(
        "SELECT name, rating, solved_count, tags FROM problemset WHERE external_id = '4/A'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(name, "Watermelon");
    assert_eq!(rating, Some(800));
    assert_eq!(solved, 756_595);
    assert!(tags.starts_with('['), "{tags}");
    let unrated: Option<i64> =
        sqlx::query_scalar("SELECT rating FROM problemset WHERE external_id = '2292/H'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(unrated, None);
}

#[tokio::test]
async fn fetches_when_missing_or_over_24_hours_old_and_skips_otherwise() {
    let pool = open_in_memory().await.unwrap();
    let api = FakeApi::new();
    let cf = client(&api);

    assert_eq!(
        refresh_problemset(&pool, &cf, T0).await.unwrap(),
        Refresh::Fetched(5)
    );
    assert_eq!(
        refresh_problemset(&pool, &cf, T0 + 23 * HOUR)
            .await
            .unwrap(),
        Refresh::Fresh
    );
    assert_eq!(api.calls(), 1);
    assert_eq!(
        refresh_problemset(&pool, &cf, T0 + 25 * HOUR)
            .await
            .unwrap(),
        Refresh::Fetched(5)
    );
    assert_eq!(api.calls(), 2);
}

#[tokio::test]
async fn a_failed_fetch_keeps_the_old_catalogue_and_the_record() {
    let pool = open_in_memory().await.unwrap();
    let api = FakeApi::new();
    let cf = client(&api);
    refresh_problemset(&pool, &cf, T0).await.unwrap();
    sqlx::query("UPDATE problemset SET name = 'old'")
        .execute(&pool)
        .await
        .unwrap();
    api.set_failing(true);

    let err = refresh_problemset(&pool, &cf, T0 + 30 * HOUR)
        .await
        .unwrap_err();

    assert!(matches!(err, Error::Network(_)), "{err:?}");
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM problemset WHERE name = 'old'")
            .await
            .unwrap(),
        5
    );
    api.set_failing(false);
    // The record was not advanced, so the next sync tries again at once.
    assert_eq!(
        refresh_problemset(&pool, &cf, T0 + 30 * HOUR + 1)
            .await
            .unwrap(),
        Refresh::Fetched(5)
    );
}

#[tokio::test]
async fn fills_null_ratings_and_never_overwrites_a_stored_one() {
    let pool = open_in_memory().await.unwrap();
    synced(&pool, "4/A", None).await.unwrap();
    synced(&pool, "1/A", Some(1234)).await.unwrap();
    synced(&pool, "2292/H", None).await.unwrap(); // catalogue has no rating either
    synced(&pool, "999/Z", None).await.unwrap(); // not in the catalogue
    let api = FakeApi::new();

    refresh_problemset(&pool, &client(&api), T0).await.unwrap();

    assert_eq!(rating(&pool, "4/A").await.unwrap(), Some(800));
    assert_eq!(rating(&pool, "1/A").await.unwrap(), Some(1234));
    assert_eq!(rating(&pool, "2292/H").await.unwrap(), None);
    assert_eq!(rating(&pool, "999/Z").await.unwrap(), None);
}

#[tokio::test]
async fn fills_ratings_from_the_stored_catalogue_when_the_fetch_is_skipped() {
    let pool = open_in_memory().await.unwrap();
    let api = FakeApi::new();
    let cf = client(&api);
    refresh_problemset(&pool, &cf, T0).await.unwrap();
    synced(&pool, "1/B", None).await.unwrap();

    assert_eq!(
        refresh_problemset(&pool, &cf, T0 + HOUR).await.unwrap(),
        Refresh::Fresh
    );

    assert_eq!(rating(&pool, "1/B").await.unwrap(), Some(1600));
}
