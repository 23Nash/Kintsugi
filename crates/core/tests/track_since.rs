use tracker_core::accounts::add_account;
use tracker_core::review::{OwnerAction, ProblemStatus, list_problems, record_action, today_queue};
use tracker_core::settings::{get_settings, set_track_failures_since};
use tracker_core::tracker::{ImportedSubmission, NewProblem, Verdict, import_submissions};
use tracker_core::{Error, Pool, open_in_memory};

const DAY: i64 = 86_400;
/// 2023-11-14T22:13:20Z.
const T0: i64 = 1_700_000_000;

fn sub(id: u32, problem: &str, verdict: Verdict, at: i64) -> ImportedSubmission {
    ImportedSubmission {
        external_id: id.to_string(),
        problem: NewProblem {
            judge: "codeforces".into(),
            external_id: problem.into(),
            name: format!("Problem {problem}"),
            url: None,
            rating: Some(1500),
            contest_id: None,
            problem_index: None,
        },
        verdict,
        raw_verdict: None,
        language: None,
        submitted_at: at,
        time_ms: None,
        memory_bytes: None,
    }
}

async fn seeded() -> tracker_core::Result<Pool> {
    let pool = open_in_memory().await?;
    let batch = [
        // Failed on 2023-11-04.
        sub(1, "1/B", Verdict::Wrong, T0 - 10 * DAY),
        // Struggled, then accepted, on 2023-11-10.
        sub(2, "1/C", Verdict::Wrong, T0 - 4 * DAY),
        sub(3, "1/C", Verdict::Time, T0 - 4 * DAY + 60),
        sub(4, "1/C", Verdict::Accepted, T0 - 4 * DAY + 120),
        // Failed on 2023-11-09, accepted on 2023-11-11.
        sub(5, "1/D", Verdict::Wrong, T0 - 5 * DAY),
        sub(6, "1/D", Verdict::Accepted, T0 - 3 * DAY),
        // Only a compile error.
        sub(7, "1/E", Verdict::Compile, T0 - DAY),
    ];
    import_submissions(&pool, "codeforces", &batch).await?;
    Ok(pool)
}

/// The first handle was added on 2023-12-10 at 05:00 UTC: the default cutoff is
/// 2023-11-10 00:00 UTC, 30 days before.
async fn with_first_handle(pool: &Pool) -> tracker_core::Result<()> {
    add_account(pool, "codeforces", "tourist").await?;
    sqlx::query("UPDATE accounts SET created_at = '2023-12-10T05:00:00.000Z'")
        .execute(pool)
        .await?;
    Ok(())
}

async fn status_of(pool: &Pool, external_id: &str) -> tracker_core::Result<ProblemStatus> {
    let problem = list_problems(pool)
        .await?
        .into_iter()
        .find(|p| p.external_id == external_id)
        .ok_or(Error::NotFound)?;
    Ok(problem.status)
}

#[tokio::test]
async fn old_failures_stay_history_and_out_of_today() {
    let pool = seeded().await.unwrap();
    with_first_handle(&pool).await.unwrap();

    assert_eq!(
        status_of(&pool, "1/B").await.unwrap(),
        ProblemStatus::Attempted
    );
    assert_eq!(
        status_of(&pool, "1/D").await.unwrap(),
        ProblemStatus::Solved
    );
    // Struggled after the cutoff day began: still tracked.
    assert_eq!(
        status_of(&pool, "1/C").await.unwrap(),
        ProblemStatus::Broken
    );
    let today = today_queue(&pool, T0 + 10 * DAY, 0).await.unwrap();
    let names: Vec<&str> = today.items.iter().map(|p| p.external_id.as_str()).collect();
    assert_eq!(names, ["1/C"]);
}

#[tokio::test]
async fn a_struggled_accept_before_the_cutoff_is_solved_but_untracked() {
    let pool = seeded().await.unwrap();
    set_track_failures_since(&pool, Some("2023-11-12"))
        .await
        .unwrap();

    assert_eq!(
        status_of(&pool, "1/C").await.unwrap(),
        ProblemStatus::Solved
    );
}

#[tokio::test]
async fn moving_the_date_earlier_brings_old_failures_back() {
    let pool = seeded().await.unwrap();
    with_first_handle(&pool).await.unwrap();
    assert_eq!(
        status_of(&pool, "1/B").await.unwrap(),
        ProblemStatus::Attempted
    );

    set_track_failures_since(&pool, Some("2023-01-01"))
        .await
        .unwrap();

    assert_eq!(
        status_of(&pool, "1/B").await.unwrap(),
        ProblemStatus::Broken
    );
    assert_eq!(
        status_of(&pool, "1/D").await.unwrap(),
        ProblemStatus::Repaired
    );
    set_track_failures_since(&pool, None).await.unwrap();
    assert_eq!(
        status_of(&pool, "1/B").await.unwrap(),
        ProblemStatus::Attempted
    );
}

#[tokio::test]
async fn owner_actions_before_the_cutoff_still_count() {
    let pool = seeded().await.unwrap();
    set_track_failures_since(&pool, Some("2023-11-30"))
        .await
        .unwrap();
    let e: i64 = sqlx::query_scalar("SELECT id FROM problems WHERE external_id = '1/E'")
        .fetch_one(&pool)
        .await
        .unwrap();

    record_action(&pool, e, OwnerAction::Failed, T0, 0)
        .await
        .unwrap();

    assert_eq!(
        status_of(&pool, "1/E").await.unwrap(),
        ProblemStatus::Broken
    );
}

#[tokio::test]
async fn the_date_defaults_to_30_days_before_the_first_handle_and_validates() {
    let pool = open_in_memory().await.unwrap();
    assert_eq!(
        get_settings(&pool)
            .await
            .unwrap()
            .effective_track_failures_since,
        None
    );

    add_account(&pool, "codeforces", "tourist").await.unwrap();
    sqlx::query("UPDATE accounts SET created_at = '2026-12-01T17:45:10.000Z'")
        .execute(&pool)
        .await
        .unwrap();
    let s = get_settings(&pool).await.unwrap();
    assert_eq!(s.track_failures_since, None);
    assert_eq!(
        s.effective_track_failures_since.as_deref(),
        Some("2026-11-01T00:00:00.000Z")
    );

    let s = set_track_failures_since(&pool, Some("2026-06-15"))
        .await
        .unwrap();
    assert_eq!(
        s.track_failures_since.as_deref(),
        Some("2026-06-15T00:00:00.000Z")
    );
    assert_eq!(s.effective_track_failures_since, s.track_failures_since);

    assert!(matches!(
        set_track_failures_since(&pool, Some("2026-02-30")).await,
        Err(Error::Validation { field: Some(f), .. }) if f == "trackFailuresSince"
    ));
    let s = set_track_failures_since(&pool, None).await.unwrap();
    assert_eq!(s.track_failures_since, None);
    assert_eq!(
        s.effective_track_failures_since.as_deref(),
        Some("2026-11-01T00:00:00.000Z")
    );
}

#[tokio::test]
async fn default_cutoff_counts_failures_29_days_before_the_first_handle_not_31() {
    let pool = open_in_memory().await.unwrap();
    add_account(&pool, "codeforces", "tourist").await.unwrap();
    // Handle added 2023-11-14 00:00 UTC (a day start); cutoff 2023-10-15.
    sqlx::query("UPDATE accounts SET created_at = '2023-11-14T00:00:00.000Z'")
        .execute(&pool)
        .await
        .unwrap();
    let handle_day = 1_699_920_000;
    import_submissions(
        &pool,
        "codeforces",
        &[
            sub(1, "1/B", Verdict::Wrong, handle_day - 29 * DAY),
            sub(2, "1/C", Verdict::Wrong, handle_day - 31 * DAY),
        ],
    )
    .await
    .unwrap();

    assert_eq!(
        status_of(&pool, "1/B").await.unwrap(),
        ProblemStatus::Broken
    );
    assert_eq!(
        status_of(&pool, "1/C").await.unwrap(),
        ProblemStatus::Attempted
    );
}
