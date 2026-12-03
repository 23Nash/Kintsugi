//! Topics on problem summaries and detail, from the catalogue tags.

use tracker_core::review::{get_problem, list_problems};
use tracker_core::tracker::{ImportedSubmission, NewProblem, Verdict, import_submissions};
use tracker_core::{Pool, Result, open_in_memory};

async fn submit(pool: &Pool, judge: &str, id: &str) -> Result<()> {
    let sub = ImportedSubmission {
        external_id: "1".into(),
        problem: NewProblem {
            judge: judge.into(),
            external_id: id.into(),
            name: format!("Problem {id}"),
            url: None,
            rating: Some(1500),
            contest_id: None,
            problem_index: None,
        },
        verdict: Verdict::Wrong,
        raw_verdict: None,
        language: None,
        submitted_at: 1_700_000_000,
        time_ms: None,
        memory_bytes: None,
    };
    import_submissions(pool, judge, &[sub]).await?;
    Ok(())
}

async fn catalogue(pool: &Pool, judge: &str, id: &str, tags: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO problemset (judge, external_id, name, rating, solved_count, tags)
         VALUES (?, ?, 'n', 1500, 1, ?)",
    )
    .bind(judge)
    .bind(id)
    .bind(tags)
    .execute(pool)
    .await?;
    Ok(())
}

#[tokio::test]
async fn summary_and_detail_carry_sorted_topics() -> Result<()> {
    let pool = open_in_memory().await?;
    submit(&pool, "codeforces", "1A").await?;
    catalogue(
        &pool,
        "codeforces",
        "1A",
        r#"["dp","dfs and similar","greedy","shortest paths","*special"]"#,
    )
    .await?;

    let list = list_problems(&pool).await?;
    assert_eq!(list[0].topics, ["dp", "graphs", "greedy"]);
    let detail = get_problem(&pool, list[0].id).await?;
    assert_eq!(detail.problem.topics, ["dp", "graphs", "greedy"]);
    Ok(())
}

#[tokio::test]
async fn uncatalogued_and_other_judge_problems_have_no_topics() -> Result<()> {
    let pool = open_in_memory().await?;
    submit(&pool, "codeforces", "2A").await?;
    submit(&pool, "hackerrank", "2A").await?;
    catalogue(&pool, "hackerrank", "2A", r#"["dp"]"#).await?;

    for p in list_problems(&pool).await? {
        assert!(p.topics.is_empty(), "{} {}", p.judge, p.external_id);
    }
    Ok(())
}
