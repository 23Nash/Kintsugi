use tracker_core::open_in_memory;
use tracker_core::tracker::{
    ImportSummary, ImportedSubmission, NewProblem, Verdict, import_submissions,
};

fn problem(external_id: &str) -> NewProblem {
    NewProblem {
        judge: "codeforces".into(),
        external_id: external_id.into(),
        name: format!("Problem {external_id}"),
        url: None,
        rating: None,
        contest_id: Some("1950".into()),
        problem_index: Some("C".into()),
    }
}

fn sub(id: &str, problem_id: &str, verdict: Verdict, at: i64) -> ImportedSubmission {
    ImportedSubmission {
        external_id: id.into(),
        problem: problem(problem_id),
        verdict,
        raw_verdict: Some("RAW".into()),
        language: Some("C++".into()),
        submitted_at: at,
        time_ms: Some(15),
        memory_bytes: Some(1024),
    }
}

#[tokio::test]
async fn importing_the_same_batch_twice_changes_nothing_the_second_time() {
    let pool = open_in_memory().await.unwrap();
    let batch = vec![
        sub("1", "1950/C", Verdict::Wrong, 1_000),
        sub("2", "1950/C", Verdict::Accepted, 2_000),
        sub("3", "1950/D", Verdict::Accepted, 3_000),
    ];

    let first = import_submissions(&pool, "codeforces", &batch)
        .await
        .unwrap();
    let second = import_submissions(&pool, "codeforces", &batch)
        .await
        .unwrap();

    assert_eq!(
        first,
        ImportSummary {
            inserted: 3,
            updated: 0,
            unchanged: 0,
            problems_created: 2
        }
    );
    assert_eq!(
        second,
        ImportSummary {
            inserted: 0,
            updated: 0,
            unchanged: 3,
            problems_created: 0
        }
    );
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM submissions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 3);
}

#[tokio::test]
async fn a_pending_submission_becoming_final_counts_as_updated() {
    let pool = open_in_memory().await.unwrap();
    let mut pending = sub("7", "1950/C", Verdict::Pending, 5_000);
    pending.raw_verdict = None;
    import_submissions(&pool, "codeforces", &[pending])
        .await
        .unwrap();

    let done = sub("7", "1950/C", Verdict::Accepted, 5_000);
    let summary = import_submissions(&pool, "codeforces", &[done])
        .await
        .unwrap();

    assert_eq!(summary.updated, 1);
    let verdict: String = sqlx::query_scalar("SELECT verdict FROM submissions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(verdict, "accepted");
}

#[tokio::test]
async fn submitted_at_is_stored_as_iso_utc() {
    let pool = open_in_memory().await.unwrap();
    import_submissions(
        &pool,
        "codeforces",
        &[sub("1", "1950/C", Verdict::Accepted, 1_794_066_910)],
    )
    .await
    .unwrap();

    let at: String = sqlx::query_scalar("SELECT submitted_at FROM submissions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(at, tracker_core::time::iso_from_unix(1_794_066_910));
}

#[tokio::test]
async fn a_later_rating_fills_in_and_a_missing_one_keeps_the_stored_value() {
    let pool = open_in_memory().await.unwrap();
    import_submissions(
        &pool,
        "codeforces",
        &[sub("1", "1950/C", Verdict::Wrong, 1)],
    )
    .await
    .unwrap();
    let mut rated = sub("2", "1950/C", Verdict::Accepted, 2);
    rated.problem.rating = Some(1400);
    import_submissions(&pool, "codeforces", &[rated])
        .await
        .unwrap();
    import_submissions(
        &pool,
        "codeforces",
        &[sub("3", "1950/C", Verdict::Accepted, 3)],
    )
    .await
    .unwrap();

    let rating: Option<i64> = sqlx::query_scalar("SELECT rating FROM problems")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rating, Some(1400));
}

#[tokio::test]
async fn unknown_judge_is_a_validation_error() {
    let pool = open_in_memory().await.unwrap();
    let err = import_submissions(&pool, "nojudge", &[sub("1", "1/A", Verdict::Accepted, 1)])
        .await
        .unwrap_err();
    assert!(
        matches!(err, tracker_core::Error::Validation { .. }),
        "{err:?}"
    );
}

#[tokio::test]
async fn a_failed_batch_writes_nothing() {
    let pool = open_in_memory().await.unwrap();
    let mut bad = sub("2", "1950/D", Verdict::Accepted, 2);
    bad.problem.name = " ".into();
    let batch = vec![sub("1", "1950/C", Verdict::Accepted, 1), bad];

    assert!(
        import_submissions(&pool, "codeforces", &batch)
            .await
            .is_err()
    );

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM submissions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}
