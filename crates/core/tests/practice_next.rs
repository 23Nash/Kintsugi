//! Practice next in the topic report: range, tag match, exclusion, order, limits.

use tracker_core::insights::practice_next::PracticeNext;
use tracker_core::insights::topic_report;
use tracker_core::settings::set_level_override;
use tracker_core::tracker::{ImportedSubmission, NewProblem, Verdict, import_submissions};
use tracker_core::{Pool, Result, open_in_memory};

const NOW: i64 = 1_800_000_000;

async fn submit(pool: &Pool, id: &str, rating: i64, verdict: Verdict) -> Result<()> {
    let sub = ImportedSubmission {
        external_id: format!("{id}#0"),
        problem: NewProblem {
            judge: "codeforces".into(),
            external_id: id.into(),
            name: format!("Problem {id}"),
            url: None,
            rating: Some(rating),
            contest_id: None,
            problem_index: None,
        },
        verdict,
        raw_verdict: None,
        language: None,
        submitted_at: NOW - 86_400,
        time_ms: None,
        memory_bytes: None,
    };
    import_submissions(pool, "codeforces", &[sub]).await?;
    Ok(())
}

async fn catalogue(pool: &Pool, id: &str, rating: i64, solved: i64, tags: &[&str]) -> Result<()> {
    sqlx::query(
        "INSERT INTO problemset (judge, external_id, name, rating, solved_count, tags)
         VALUES ('codeforces', ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(format!("Problem {id}"))
    .bind(rating)
    .bind(solved)
    .bind(format!("{tags:?}"))
    .execute(pool)
    .await?;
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

/// Level 2000 by override; `dp` has 8 failed problems, so it is Weak. Its
/// level lands well under it, and the tests read it back to place the range.
async fn weak_dp(pool: &Pool) -> Result<i64> {
    set_level_override(pool, Some(2000)).await?;
    for i in 0..8 {
        submit(pool, &format!("dp/{i}"), 1500, Verdict::Wrong).await?;
        catalogue(pool, &format!("dp/{i}"), 1500, 1, &["dp"]).await?;
    }
    let report = topic_report(pool, NOW).await?;
    let dp = report
        .topics
        .iter()
        .find(|t| t.topic == "dp")
        .ok_or(tracker_core::Error::NotFound)?;
    assert!(dp.weak, "dp should be weak, level {}", dp.level);
    Ok((dp.level / 100.0).round() as i64 * 100)
}

async fn problems_for(pool: &Pool, topic: &str) -> Result<Vec<String>> {
    let report = topic_report(pool, NOW).await?;
    let entry: Option<&PracticeNext> = report.practice_next.iter().find(|p| p.topic == topic);
    Ok(entry
        .map(|p| p.problems.iter().map(|s| s.external_id.clone()).collect())
        .unwrap_or_default())
}

#[tokio::test]
async fn no_weak_topics_gives_no_practice() -> Result<()> {
    let pool = open_in_memory().await?;
    submit(&pool, "dp/0", 1500, Verdict::Accepted).await?;
    catalogue(&pool, "9/A", 1500, 5, &["dp"]).await?;

    let report = topic_report(&pool, NOW).await?;

    assert!(report.practice_next.is_empty());
    Ok(())
}

#[tokio::test]
async fn the_range_runs_from_the_rounded_level_up_200() -> Result<()> {
    let pool = open_in_memory().await?;
    let low = weak_dp(&pool).await?;
    catalogue(&pool, "1/A", low - 100, 9, &["dp"]).await?;
    catalogue(&pool, "2/A", low, 9, &["dp"]).await?;
    catalogue(&pool, "3/A", low + 200, 9, &["dp"]).await?;
    catalogue(&pool, "4/A", low + 300, 9, &["dp"]).await?;

    assert_eq!(problems_for(&pool, "dp").await?, ["2/A", "3/A"]);
    Ok(())
}

#[tokio::test]
async fn only_problems_with_a_tag_mapping_to_the_topic_count() -> Result<()> {
    let pool = open_in_memory().await?;
    let low = weak_dp(&pool).await?;
    catalogue(&pool, "1/A", low, 9, &["greedy"]).await?;
    catalogue(&pool, "2/A", low, 8, &["math", "dp"]).await?;

    assert_eq!(problems_for(&pool, "dp").await?, ["2/A"]);
    Ok(())
}

#[tokio::test]
async fn submitted_problems_are_skipped() -> Result<()> {
    let pool = open_in_memory().await?;
    let low = weak_dp(&pool).await?;
    catalogue(&pool, "1/A", low, 9, &["dp"]).await?;
    catalogue(&pool, "2/A", low, 8, &["dp"]).await?;
    submit(&pool, "1/A", low, Verdict::Wrong).await?;

    assert_eq!(problems_for(&pool, "dp").await?, ["2/A"]);
    Ok(())
}

#[tokio::test]
async fn most_solved_first_then_external_id_and_at_most_3() -> Result<()> {
    let pool = open_in_memory().await?;
    let low = weak_dp(&pool).await?;
    catalogue(&pool, "5/B", low, 5, &["dp"]).await?;
    catalogue(&pool, "5/A", low, 5, &["dp"]).await?;
    catalogue(&pool, "6/A", low, 50, &["dp"]).await?;
    catalogue(&pool, "7/A", low, 1, &["dp"]).await?;

    assert_eq!(problems_for(&pool, "dp").await?, ["6/A", "5/A", "5/B"]);
    Ok(())
}

#[tokio::test]
async fn started_problems_are_marked_and_carry_a_url() -> Result<()> {
    let pool = open_in_memory().await?;
    let low = weak_dp(&pool).await?;
    catalogue(&pool, "1/A", low, 9, &["dp"]).await?;
    catalogue(&pool, "2/A", low, 8, &["dp"]).await?;
    folder(&pool, "2/A").await?;

    let report = topic_report(&pool, NOW).await?;
    let problems = &report.practice_next[0].problems;

    assert!(!problems[0].started);
    assert!(problems[1].started);
    assert!(
        problems[0].url.ends_with("/problemset/problem/1/A"),
        "{}",
        problems[0].url
    );
    Ok(())
}

#[tokio::test]
async fn a_weak_topic_with_no_match_is_listed_with_no_problems() -> Result<()> {
    let pool = open_in_memory().await?;
    weak_dp(&pool).await?;

    let report = topic_report(&pool, NOW).await?;

    assert_eq!(report.practice_next.len(), 1);
    assert_eq!(report.practice_next[0].topic, "dp");
    assert!(report.practice_next[0].problems.is_empty());
    Ok(())
}
