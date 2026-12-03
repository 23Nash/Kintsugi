//! Suggestions on Today: the rating band, the order, exclusion and `started`.

use tracker_core::practice::problem_page_url;
use tracker_core::review::today_queue;
use tracker_core::tracker::{ImportedSubmission, NewProblem, Verdict, import_submissions};
use tracker_core::{Error, Pool, Result, open_in_memory};

const T0: i64 = 1_800_000_000;

async fn catalogue(pool: &Pool, id: &str, rating: Option<i64>, solved: i64) -> Result<()> {
    sqlx::query(
        "INSERT INTO problemset (judge, external_id, name, rating, solved_count)
         VALUES ('codeforces', ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(format!("Problem {id}"))
    .bind(rating)
    .bind(solved)
    .execute(pool)
    .await?;
    Ok(())
}

async fn submit(pool: &Pool, id: &str) -> Result<()> {
    let sub = ImportedSubmission {
        external_id: "1".into(),
        problem: NewProblem {
            judge: "codeforces".into(),
            external_id: id.into(),
            name: format!("Problem {id}"),
            url: None,
            rating: Some(800),
            contest_id: None,
            problem_index: None,
        },
        verdict: Verdict::Wrong,
        raw_verdict: None,
        language: None,
        submitted_at: T0 - 100,
        time_ms: None,
        memory_bytes: None,
    };
    import_submissions(pool, "codeforces", &[sub]).await?;
    Ok(())
}

async fn folder(pool: &Pool, id: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO solution_folders (judge, external_id, name, url, path, source_file)
         VALUES ('codeforces', ?, 'n', 'u', 'p', 'Main.java')",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn ids(pool: &Pool) -> Result<Vec<String>> {
    let today = today_queue(pool, T0, 0).await?;
    Ok(today
        .suggestions
        .into_iter()
        .map(|s| s.external_id)
        .collect())
}

#[tokio::test]
async fn suggestions_keep_only_the_800_to_1000_band() {
    let pool = open_in_memory().await.unwrap();
    catalogue(&pool, "1/A", Some(799), 90).await.unwrap();
    catalogue(&pool, "2/A", Some(800), 80).await.unwrap();
    catalogue(&pool, "3/A", Some(1000), 70).await.unwrap();
    catalogue(&pool, "4/A", Some(1001), 60).await.unwrap();
    catalogue(&pool, "5/A", None, 50).await.unwrap();

    assert_eq!(ids(&pool).await.unwrap(), ["2/A", "3/A"]);
}

#[tokio::test]
async fn suggestions_are_most_solved_first_then_id_and_at_most_3() {
    let pool = open_in_memory().await.unwrap();
    catalogue(&pool, "9/A", Some(800), 10).await.unwrap();
    catalogue(&pool, "8/B", Some(900), 50).await.unwrap();
    catalogue(&pool, "8/A", Some(900), 50).await.unwrap();
    catalogue(&pool, "7/A", Some(1000), 20).await.unwrap();

    assert_eq!(ids(&pool).await.unwrap(), ["8/A", "8/B", "7/A"]);
}

#[tokio::test]
async fn a_problem_the_owner_submitted_is_not_suggested() {
    let pool = open_in_memory().await.unwrap();
    catalogue(&pool, "1/A", Some(800), 30).await.unwrap();
    catalogue(&pool, "2/A", Some(800), 20).await.unwrap();
    submit(&pool, "1/A").await.unwrap();

    assert_eq!(ids(&pool).await.unwrap(), ["2/A"]);
}

#[tokio::test]
async fn a_problem_with_a_solution_folder_stays_and_is_marked_started() {
    let pool = open_in_memory().await.unwrap();
    catalogue(&pool, "1/A", Some(800), 30).await.unwrap();
    catalogue(&pool, "2/A", Some(800), 20).await.unwrap();
    folder(&pool, "1/A").await.unwrap();

    let today = today_queue(&pool, T0, 0).await.unwrap();

    let started: Vec<(&str, bool)> = today
        .suggestions
        .iter()
        .map(|s| (s.external_id.as_str(), s.started))
        .collect();
    assert_eq!(started, [("1/A", true), ("2/A", false)]);
    assert_eq!(today.suggestions[0].name, "Problem 1/A");
    assert_eq!(today.suggestions[0].rating, 800);
    assert_eq!(today.suggestions[0].solved_count, 30);
    assert_eq!(
        today.suggestions[0].url,
        "https://codeforces.com/problemset/problem/1/A"
    );
}

#[tokio::test]
async fn suggestions_do_not_enter_the_queue_or_the_cap() {
    let pool = open_in_memory().await.unwrap();
    catalogue(&pool, "1/A", Some(800), 30).await.unwrap();

    let today = today_queue(&pool, T0, 0).await.unwrap();

    assert!(today.items.is_empty());
    assert_eq!(today.more, 0);
    assert_eq!(today.done_today, 0);
    assert_eq!(today.suggestions.len(), 1);
}

#[tokio::test]
async fn the_fetch_time_is_none_until_the_catalogue_was_fetched() {
    let pool = open_in_memory().await.unwrap();
    assert_eq!(
        today_queue(&pool, T0, 0)
            .await
            .unwrap()
            .catalogue_fetched_at,
        None
    );

    sqlx::query(
        "INSERT INTO fetch_record (source, fetched_at)
         VALUES ('codeforces.problemset', '2027-01-15T08:00:00.000Z')",
    )
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        today_queue(&pool, T0, 0)
            .await
            .unwrap()
            .catalogue_fetched_at,
        Some("2027-01-15T08:00:00.000Z".into())
    );
}

#[tokio::test]
async fn the_problem_page_url_comes_from_the_judge_base_url() {
    let pool = open_in_memory().await.unwrap();

    let url = problem_page_url(&pool, "codeforces", "1950/C")
        .await
        .unwrap();

    assert_eq!(url, "https://codeforces.com/problemset/problem/1950/C");
    assert!(matches!(
        problem_page_url(&pool, "codeforces", "1950/C?x=1").await,
        Err(Error::Validation { .. })
    ));
    assert!(matches!(
        problem_page_url(&pool, "nowhere", "1/A").await,
        Err(Error::NotFound)
    ));
}
