use tracker_core::review::{
    OwnerAction, ProblemStatus, get_problem, list_problems, record_action, today_queue,
};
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
        // Clean first solve.
        sub(1, "1/A", Verdict::Accepted, T0 - 20 * DAY),
        // Failed 10 days ago: due 7 days ago.
        sub(2, "1/B", Verdict::Wrong, T0 - 10 * DAY),
        // Struggled 4 days ago: due yesterday.
        sub(3, "1/C", Verdict::Wrong, T0 - 4 * DAY),
        sub(4, "1/C", Verdict::Time, T0 - 4 * DAY + 60),
        sub(5, "1/C", Verdict::Accepted, T0 - 4 * DAY + 120),
        // Failed, then cleanly re-solved 2 days later: repaired, next due in a week.
        sub(6, "1/D", Verdict::Wrong, T0 - 5 * DAY),
        sub(7, "1/D", Verdict::Accepted, T0 - 3 * DAY),
        // Only a compile error.
        sub(8, "1/E", Verdict::Compile, T0 - DAY),
    ];
    import_submissions(&pool, "codeforces", &batch).await?;
    Ok(pool)
}

async fn id_of(pool: &Pool, external_id: &str) -> tracker_core::Result<i64> {
    Ok(
        sqlx::query_scalar("SELECT id FROM problems WHERE external_id = ?")
            .bind(external_id)
            .fetch_one(pool)
            .await?,
    )
}

#[tokio::test]
async fn problems_show_their_derived_status() {
    let pool = seeded().await.unwrap();

    let problems = list_problems(&pool).await.unwrap();

    let status: Vec<(&str, ProblemStatus)> = problems
        .iter()
        .map(|p| (p.external_id.as_str(), p.status))
        .collect();
    assert_eq!(
        status,
        [
            ("1/E", ProblemStatus::Attempted),
            ("1/D", ProblemStatus::Repaired),
            ("1/C", ProblemStatus::Broken),
            ("1/B", ProblemStatus::Broken),
            ("1/A", ProblemStatus::Solved),
        ]
    );
    let d = &problems[1];
    assert!(d.ever_repaired);
    assert_eq!(d.review_step, Some(2));
    assert_eq!(d.submissions, 2);
    assert_eq!(d.due_at.as_deref(), Some("2023-11-21T22:13:20.000Z"));
    let b = &problems[3];
    assert_eq!(b.due_at.as_deref(), Some("2023-11-07T22:13:20.000Z"));
    assert_eq!(problems[4].due_at, None);
}

#[tokio::test]
async fn today_lists_due_broken_problems_most_overdue_first() {
    let pool = seeded().await.unwrap();

    let today = today_queue(&pool, T0, 0).await.unwrap();

    let names: Vec<&str> = today.items.iter().map(|p| p.external_id.as_str()).collect();
    assert_eq!(names, ["1/B", "1/C"]);
    assert_eq!((today.more, today.done_today, today.daily_cap), (0, 0, 3));
}

#[tokio::test]
async fn solving_from_today_counts_as_a_review_and_repairs_it() {
    let pool = seeded().await.unwrap();
    let b = id_of(&pool, "1/B").await.unwrap();

    record_action(&pool, b, OwnerAction::Solved, T0, 0)
        .await
        .unwrap();

    let today = today_queue(&pool, T0 + 60, 0).await.unwrap();
    assert_eq!(today.done_today, 1);
    assert!(today.items.iter().all(|p| p.id != b));
    let problems = list_problems(&pool).await.unwrap();
    let b = problems.iter().find(|p| p.id == b).unwrap();
    assert_eq!(b.status, ProblemStatus::Repaired);
}

#[tokio::test]
async fn skip_retires_and_snooze_hides_until_tomorrow() {
    let pool = seeded().await.unwrap();
    let b = id_of(&pool, "1/B").await.unwrap();
    let c = id_of(&pool, "1/C").await.unwrap();

    record_action(&pool, b, OwnerAction::Skip, T0, 0)
        .await
        .unwrap();
    record_action(&pool, c, OwnerAction::Snooze, T0, 0)
        .await
        .unwrap();

    assert!(
        today_queue(&pool, T0 + 60, 0)
            .await
            .unwrap()
            .items
            .is_empty()
    );
    let tomorrow = today_queue(&pool, T0 + DAY, 0).await.unwrap();
    let ids: Vec<i64> = tomorrow.items.iter().map(|p| p.id).collect();
    assert_eq!(ids, [c]);
    let problems = list_problems(&pool).await.unwrap();
    assert_eq!(
        problems.iter().find(|p| p.id == b).unwrap().status,
        ProblemStatus::Retired
    );
}

#[tokio::test]
async fn failing_from_today_reschedules_in_three_days() {
    let pool = seeded().await.unwrap();
    let b = id_of(&pool, "1/B").await.unwrap();

    record_action(&pool, b, OwnerAction::Failed, T0, 0)
        .await
        .unwrap();

    let problems = list_problems(&pool).await.unwrap();
    let b = problems.iter().find(|p| p.id == b).unwrap();
    assert_eq!(b.status, ProblemStatus::Broken);
    assert_eq!(b.due_at.as_deref(), Some("2023-11-17T22:13:20.000Z"));
}

#[tokio::test]
async fn an_action_on_a_missing_problem_is_not_found() {
    let pool = seeded().await.unwrap();
    let err = record_action(&pool, 9999, OwnerAction::Skip, T0, 0)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::NotFound), "{err:?}");
}

#[tokio::test]
async fn get_problem_returns_summary_and_submissions_newest_first() -> tracker_core::Result<()> {
    let pool = seeded().await?;
    let id = id_of(&pool, "1/D").await?;
    let detail = get_problem(&pool, id).await?;

    assert_eq!(detail.problem.status, ProblemStatus::Repaired);
    assert!(detail.problem.ever_repaired);
    let verdicts: Vec<_> = detail.submissions.iter().map(|s| s.verdict).collect();
    assert_eq!(verdicts, [Verdict::Accepted, Verdict::Wrong]);
    assert!(detail.submissions[0].submitted_at > detail.submissions[1].submitted_at);

    let listed = list_problems(&pool)
        .await?
        .into_iter()
        .find(|p| p.id == id)
        .expect("listed");
    assert_eq!(detail.problem, listed);
    Ok(())
}

#[tokio::test]
async fn get_problem_follows_skip_and_unskip() -> tracker_core::Result<()> {
    let pool = seeded().await?;
    let id = id_of(&pool, "1/B").await?;
    assert_eq!(
        get_problem(&pool, id).await?.problem.status,
        ProblemStatus::Broken
    );
    record_action(&pool, id, OwnerAction::Skip, T0, 0).await?;
    assert_eq!(
        get_problem(&pool, id).await?.problem.status,
        ProblemStatus::Retired
    );
    record_action(&pool, id, OwnerAction::Unskip, T0 + 1, 0).await?;
    assert_eq!(
        get_problem(&pool, id).await?.problem.status,
        ProblemStatus::Broken
    );
    Ok(())
}

#[tokio::test]
async fn get_problem_for_a_missing_id_is_not_found() -> tracker_core::Result<()> {
    let pool = seeded().await?;
    let err = get_problem(&pool, 9999).await.unwrap_err();
    assert!(matches!(err, Error::NotFound), "{err:?}");
    Ok(())
}

async fn imported(subs: &[ImportedSubmission]) -> tracker_core::Result<Pool> {
    let pool = open_in_memory().await?;
    import_submissions(&pool, "codeforces", subs).await?;
    Ok(pool)
}

async fn only_problem(pool: &Pool) -> tracker_core::Result<tracker_core::review::ProblemSummary> {
    Ok(list_problems(pool).await?.remove(0))
}

#[tokio::test]
async fn a_clean_resolve_47_hours_after_a_failure_is_practice() {
    let pool = imported(&[
        sub(1, "1/A", Verdict::Wrong, T0),
        sub(2, "1/A", Verdict::Accepted, T0 + 47 * 3600),
    ])
    .await
    .unwrap();

    let p = only_problem(&pool).await.unwrap();

    assert_eq!(p.status, ProblemStatus::Broken);
    assert_eq!(p.due_at.as_deref(), Some("2023-11-19T21:13:20.000Z"));
}

#[tokio::test]
async fn a_clean_resolve_48_hours_after_a_failure_repairs_it() {
    let pool = imported(&[
        sub(1, "1/A", Verdict::Wrong, T0),
        sub(2, "1/A", Verdict::Accepted, T0 + 48 * 3600),
    ])
    .await
    .unwrap();

    assert_eq!(
        only_problem(&pool).await.unwrap().status,
        ProblemStatus::Repaired
    );
}

#[tokio::test]
async fn a_later_step_still_counts_a_review_after_half_the_interval() {
    // Repaired on day 3 (10-day interval next): a clean solve 5 days later is a review.
    let pool = imported(&[
        sub(1, "1/A", Verdict::Wrong, T0),
        sub(2, "1/A", Verdict::Accepted, T0 + 3 * DAY),
        sub(3, "1/A", Verdict::Accepted, T0 + 8 * DAY),
    ])
    .await
    .unwrap();

    let p = only_problem(&pool).await.unwrap();

    assert_eq!(p.status, ProblemStatus::Repaired);
    assert_eq!(p.review_step, Some(3));
}

#[tokio::test]
async fn a_struggle_on_a_mastered_problem_breaks_it_but_stays_gold() {
    let pool = imported(&[
        sub(1, "1/A", Verdict::Wrong, T0),
        sub(2, "1/A", Verdict::Accepted, T0 + 3 * DAY),
        sub(3, "1/A", Verdict::Accepted, T0 + 13 * DAY),
        sub(4, "1/A", Verdict::Accepted, T0 + 43 * DAY),
        sub(5, "1/A", Verdict::Accepted, T0 + 133 * DAY),
    ])
    .await
    .unwrap();
    assert_eq!(
        only_problem(&pool).await.unwrap().status,
        ProblemStatus::Mastered
    );

    let later = T0 + 200 * DAY;
    import_submissions(
        &pool,
        "codeforces",
        &[
            sub(6, "1/A", Verdict::Wrong, later),
            sub(7, "1/A", Verdict::Time, later + 60),
            sub(8, "1/A", Verdict::Accepted, later + 120),
        ],
    )
    .await
    .unwrap();

    let p = only_problem(&pool).await.unwrap();
    assert_eq!(p.status, ProblemStatus::Broken);
    assert!(p.ever_repaired);
    assert_eq!(p.review_step, Some(1));
}

#[tokio::test]
async fn a_clean_solve_1_hour_after_reading_the_editorial_is_practice() {
    let pool = imported(&[sub(1, "1/A", Verdict::Accepted, T0 + 3600)])
        .await
        .unwrap();
    let id = id_of(&pool, "1/A").await.unwrap();

    record_action(&pool, id, OwnerAction::Editorial, T0, 0)
        .await
        .unwrap();

    assert_eq!(
        only_problem(&pool).await.unwrap().status,
        ProblemStatus::Broken
    );
}

#[tokio::test]
async fn a_clean_solve_49_hours_after_reading_the_editorial_repairs_it() {
    let pool = imported(&[sub(1, "1/A", Verdict::Accepted, T0 + 49 * 3600)])
        .await
        .unwrap();
    let id = id_of(&pool, "1/A").await.unwrap();

    record_action(&pool, id, OwnerAction::Editorial, T0, 0)
        .await
        .unwrap();

    assert_eq!(
        only_problem(&pool).await.unwrap().status,
        ProblemStatus::Repaired
    );
}

#[tokio::test]
async fn the_detail_lists_owner_actions_newest_first_with_the_editorial_apart() {
    let pool = imported(&[sub(1, "1/A", Verdict::Wrong, T0 - DAY)])
        .await
        .unwrap();
    let id = id_of(&pool, "1/A").await.unwrap();
    record_action(&pool, id, OwnerAction::Failed, T0, 0)
        .await
        .unwrap();
    record_action(&pool, id, OwnerAction::Editorial, T0 + 60, 0)
        .await
        .unwrap();

    let actions = get_problem(&pool, id).await.unwrap().actions;

    let seen: Vec<_> = actions
        .iter()
        .map(|a| (a.kind.as_str(), a.reason.as_deref(), a.created_at.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            ("failed", Some("editorial"), "2023-11-14T22:14:20.000Z"),
            ("failed", None, "2023-11-14T22:13:20.000Z"),
        ]
    );
}

#[tokio::test]
async fn problem_detail_carries_the_solution_folder_only_when_one_exists() {
    let pool = open_in_memory().await.unwrap();
    import_submissions(&pool, "codeforces", &[sub(1, "1/A", Verdict::Wrong, T0)])
        .await
        .unwrap();
    let id = id_of(&pool, "1/A").await.unwrap();
    assert_eq!(get_problem(&pool, id).await.unwrap().folder, None);

    sqlx::query(
        "INSERT INTO solution_folders (judge, external_id, name, url, path, source_file)
         VALUES ('codeforces', '1/A', 'A', 'u', 'sol/1A', 'Main.java')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let folder = get_problem(&pool, id).await.unwrap().folder.unwrap();
    assert_eq!(folder.path, "sol/1A");
    assert_eq!(folder.source_file, "Main.java");
}
