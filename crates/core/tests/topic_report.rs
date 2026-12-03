//! The topic report: first-attempt scoring, topic levels, weak flags, left-out counts.

use tracker_core::insights::LevelSource;
use tracker_core::insights::{TopicReport, TopicRow, topic_report};
use tracker_core::review::{OwnerAction, record_action};
use tracker_core::settings::{set_level_override, set_track_failures_since};
use tracker_core::tracker::{ImportedSubmission, NewProblem, Verdict, import_submissions};
use tracker_core::{Pool, Result, open_in_memory};

const DAY: i64 = 86_400;
/// 2026-12-03 or so.
const NOW: i64 = 1_800_000_000;
/// A first attempt this long ago.
const THEN: i64 = NOW - 30 * DAY;

use Verdict::{Accepted as AC, Wrong as WA};

/// Seeds one problem on `judge` with its submissions `(verdict, seconds after THEN)`.
/// `tags` of `None` leaves the problem out of the catalogue.
async fn seed_on(
    pool: &Pool,
    judge: &str,
    id: &str,
    rating: Option<i64>,
    tags: Option<&[&str]>,
    subs: &[(Verdict, i64)],
) -> Result<()> {
    let batch: Vec<ImportedSubmission> = subs
        .iter()
        .enumerate()
        .map(|(i, &(verdict, offset))| ImportedSubmission {
            external_id: format!("{id}#{i}"),
            problem: NewProblem {
                judge: judge.into(),
                external_id: id.into(),
                name: format!("Problem {id}"),
                url: None,
                rating,
                contest_id: None,
                problem_index: None,
            },
            verdict,
            raw_verdict: None,
            language: None,
            submitted_at: THEN + offset,
            time_ms: None,
            memory_bytes: None,
        })
        .collect();
    import_submissions(pool, judge, &batch).await?;
    if let Some(tags) = tags {
        sqlx::query(
            "INSERT INTO problemset (judge, external_id, name, rating, tags)
             VALUES (?, ?, 'n', ?, ?)",
        )
        .bind(judge)
        .bind(id)
        .bind(rating)
        .bind(format!("{tags:?}"))
        .execute(pool)
        .await?;
    }
    Ok(())
}

async fn seed(
    pool: &Pool,
    id: &str,
    rating: i64,
    tags: &[&str],
    subs: &[(Verdict, i64)],
) -> Result<()> {
    seed_on(pool, "codeforces", id, Some(rating), Some(tags), subs).await
}

/// `count` problems in one topic, all with the same outcome.
async fn batch(pool: &Pool, tag: &str, count: usize, subs: &[(Verdict, i64)]) -> Result<()> {
    for i in 0..count {
        seed(pool, &format!("{tag}/{i}"), 1500, &[tag], subs).await?;
    }
    Ok(())
}

fn row<'a>(report: &'a TopicReport, topic: &str) -> &'a TopicRow {
    report
        .topics
        .iter()
        .find(|r| r.topic == topic)
        .unwrap_or_else(|| panic!("no row for {topic}"))
}

async fn problem_id(pool: &Pool, external_id: &str) -> Result<i64> {
    Ok(
        sqlx::query_scalar("SELECT id FROM problems WHERE external_id = ?")
            .bind(external_id)
            .fetch_one(pool)
            .await?,
    )
}

#[tokio::test]
async fn an_empty_database_has_the_prior_level_and_no_topics() -> Result<()> {
    let pool = open_in_memory().await?;

    let report = topic_report(&pool, NOW).await?;

    assert!((report.level - 1200.0).abs() < 1.0);
    assert!(report.topics.is_empty());
    assert_eq!(report.catalogue_fetched_at, None);
    assert_eq!(report.unmapped_tags, 0);
    Ok(())
}

#[tokio::test]
async fn a_topic_clearly_below_the_overall_level_is_weak() -> Result<()> {
    let pool = open_in_memory().await?;
    batch(&pool, "math", 8, &[(AC, 0)]).await?;
    batch(&pool, "dp", 4, &[(WA, 0)]).await?;

    let report = topic_report(&pool, NOW).await?;

    let dp = row(&report, "dp");
    assert!(dp.weak);
    assert!(dp.enough_data);
    assert_eq!(dp.n, 4);
    assert!(dp.gap > 50.0);
    assert!(!row(&report, "math").weak);
    assert_eq!(report.topics[0].topic, "dp");
    Ok(())
}

#[tokio::test]
async fn under_three_problems_is_not_enough_data_and_sorts_last() -> Result<()> {
    let pool = open_in_memory().await?;
    batch(&pool, "math", 6, &[(AC, 0)]).await?;
    batch(&pool, "dp", 2, &[(WA, 0)]).await?;

    let report = topic_report(&pool, NOW).await?;

    let dp = row(&report, "dp");
    assert!(!dp.enough_data);
    assert!(!dp.weak);
    assert_eq!(report.topics.last().map(|r| r.topic.as_str()), Some("dp"));
    Ok(())
}

#[tokio::test]
async fn a_struggled_first_attempt_counts_half_a_solve() -> Result<()> {
    let pool = open_in_memory().await?;
    batch(&pool, "greedy", 4, &[(AC, 0)]).await?;
    batch(&pool, "dp", 4, &[(WA, 0), (WA, 60), (AC, 120)]).await?;
    batch(&pool, "math", 4, &[(WA, 0)]).await?;

    let report = topic_report(&pool, NOW).await?;

    let (clean, struggled, failed) = (
        row(&report, "greedy").level,
        row(&report, "dp").level,
        row(&report, "math").level,
    );
    assert!(clean > struggled, "{clean} vs {struggled}");
    assert!(struggled > failed, "{struggled} vs {failed}");
    Ok(())
}

#[tokio::test]
async fn a_later_re_solve_does_not_change_the_report() -> Result<()> {
    let failed = open_in_memory().await?;
    batch(&failed, "math", 5, &[(AC, 0)]).await?;
    batch(&failed, "dp", 4, &[(WA, 0)]).await?;
    let resolved = open_in_memory().await?;
    batch(&resolved, "math", 5, &[(AC, 0)]).await?;
    batch(&resolved, "dp", 4, &[(WA, 0), (AC, 5 * DAY)]).await?;

    assert_eq!(
        topic_report(&failed, NOW).await?,
        topic_report(&resolved, NOW).await?
    );
    Ok(())
}

#[tokio::test]
async fn an_editorial_before_the_first_ac_scores_the_attempt_zero() -> Result<()> {
    let seeded = |ac_offset: i64| async move {
        let pool = open_in_memory().await?;
        batch(&pool, "math", 5, &[(AC, 0)]).await?;
        batch(&pool, "dp", 3, &[(AC, 0)]).await?;
        seed(&pool, "dp/x", 1500, &["dp"], &[(WA, 0), (AC, ac_offset)]).await?;
        Result::Ok(pool)
    };
    let editorial = seeded(3600).await?;
    let id = problem_id(&editorial, "dp/x").await?;
    record_action(&editorial, id, OwnerAction::Editorial, THEN + 1800, 0).await?;
    let plain_ac = seeded(3600).await?;
    // The same problem failed outright.
    let failed = open_in_memory().await?;
    batch(&failed, "math", 5, &[(AC, 0)]).await?;
    batch(&failed, "dp", 3, &[(AC, 0)]).await?;
    seed(&failed, "dp/x", 1500, &["dp"], &[(WA, 0), (WA, 3600)]).await?;

    let with_editorial = topic_report(&editorial, NOW).await?;
    assert_eq!(with_editorial, topic_report(&failed, NOW).await?);
    assert!(
        row(&with_editorial, "dp").level < row(&topic_report(&plain_ac, NOW).await?, "dp").level
    );
    Ok(())
}

#[tokio::test]
async fn an_editorial_after_the_first_ac_changes_nothing() -> Result<()> {
    let pool = open_in_memory().await?;
    batch(&pool, "math", 5, &[(AC, 0)]).await?;
    seed(&pool, "dp/x", 1500, &["dp"], &[(WA, 0), (AC, 3600)]).await?;
    let before = topic_report(&pool, NOW).await?;
    let id = problem_id(&pool, "dp/x").await?;

    record_action(&pool, id, OwnerAction::Editorial, THEN + 7200, 0).await?;

    assert_eq!(topic_report(&pool, NOW).await?, before);
    Ok(())
}

#[tokio::test]
async fn failures_before_the_tracking_cutoff_count() -> Result<()> {
    let pool = open_in_memory().await?;
    batch(&pool, "math", 8, &[(AC, 0)]).await?;
    batch(&pool, "dp", 4, &[(WA, 0)]).await?;
    let before = topic_report(&pool, NOW).await?;

    // THEN is well before 2030: every failure is now history to reviews.
    set_track_failures_since(&pool, Some("2030-01-01")).await?;

    assert_eq!(topic_report(&pool, NOW).await?, before);
    assert!(row(&before, "dp").weak);
    Ok(())
}

#[tokio::test]
async fn problems_are_left_out_and_counted_by_reason() -> Result<()> {
    let pool = open_in_memory().await?;
    batch(&pool, "math", 3, &[(AC, 0)]).await?;
    seed_on(&pool, "codeforces", "u/1", None, Some(&["dp"]), &[(AC, 0)]).await?;
    seed_on(&pool, "codeforces", "u/2", None, Some(&["dp"]), &[(AC, 0)]).await?;
    seed_on(&pool, "codeforces", "gym/1", Some(1500), None, &[(AC, 0)]).await?;
    seed_on(&pool, "hackerrank", "hr/1", Some(1500), None, &[(AC, 0)]).await?;

    let report = topic_report(&pool, NOW).await?;

    assert_eq!(report.left_out.unrated, 2);
    assert_eq!(report.left_out.not_in_catalogue, 1);
    assert_eq!(report.left_out.other_judge, 1);
    assert_eq!(report.topics.len(), 1);
    assert_eq!(row(&report, "math").n, 3);
    Ok(())
}

#[tokio::test]
async fn unknown_tags_are_counted_and_dropped_ones_are_not() -> Result<()> {
    let pool = open_in_memory().await?;
    seed(
        &pool,
        "a/1",
        1500,
        &["dp", "quantum", "*special"],
        &[(AC, 0)],
    )
    .await?;
    seed(
        &pool,
        "a/2",
        1500,
        &["quantum", "warp drive", "schedules"],
        &[(AC, 0)],
    )
    .await?;

    let report = topic_report(&pool, NOW).await?;

    assert_eq!(report.unmapped_tags, 2);
    assert_eq!(report.topics.len(), 1);
    Ok(())
}

#[tokio::test]
async fn a_problem_counts_in_every_topic_it_has() -> Result<()> {
    let pool = open_in_memory().await?;
    for i in 0..3 {
        seed(
            &pool,
            &format!("m/{i}"),
            1500,
            &["dp", "greedy", "dfs and similar", "shortest paths"],
            &[(AC, 0)],
        )
        .await?;
    }

    let report = topic_report(&pool, NOW).await?;

    assert_eq!(row(&report, "dp").n, 3);
    assert_eq!(row(&report, "greedy").n, 3);
    // Two tags in the same topic count once.
    assert_eq!(row(&report, "graphs").n, 3);
    Ok(())
}

#[tokio::test]
async fn the_report_says_when_the_catalogue_was_fetched() -> Result<()> {
    let pool = open_in_memory().await?;
    sqlx::query(
        "INSERT INTO fetch_record (source, fetched_at)
         VALUES ('codeforces.problemset', '2026-12-01T10:00:00.000Z')",
    )
    .execute(&pool)
    .await?;

    let report = topic_report(&pool, NOW).await?;

    assert_eq!(
        report.catalogue_fetched_at.as_deref(),
        Some("2026-12-01T10:00:00.000Z")
    );
    Ok(())
}

#[tokio::test]
async fn the_overall_level_rises_with_clean_solves_of_hard_problems() -> Result<()> {
    let pool = open_in_memory().await?;
    for i in 0..10 {
        seed(&pool, &format!("h/{i}"), 2000, &["dp"], &[(AC, 0)]).await?;
    }

    let report = topic_report(&pool, NOW).await?;

    assert!(report.level > 1500.0, "{}", report.level);
    Ok(())
}

/// `count` problems at `rating`, each solved cleanly (`clean`) or not.
async fn at_rating(pool: &Pool, rating: i64, count: usize, clean: bool) -> Result<()> {
    let subs: &[(Verdict, i64)] = if clean { &[(AC, 0)] } else { &[(WA, 0)] };
    for i in 0..count {
        seed(pool, &format!("r{rating}/{i}"), rating, &["math"], subs).await?;
    }
    Ok(())
}

#[tokio::test]
async fn bands_count_first_attempts_and_set_the_comfort_ceiling() -> Result<()> {
    let pool = open_in_memory().await?;
    at_rating(&pool, 900, 5, true).await?;
    at_rating(&pool, 1000, 5, true).await?;
    at_rating(&pool, 1250, 5, false).await?;
    // One clean solve at 1400 is too little to set the ceiling.
    at_rating(&pool, 1400, 1, true).await?;
    // A later re-solve of a failed problem does not change its band.
    seed(&pool, "late", 1250, &["math"], &[(WA, 0), (AC, 7 * DAY)]).await?;

    let report = topic_report(&pool, NOW).await?;

    let lows: Vec<i64> = report.bands.iter().map(|b| b.low).collect();
    assert_eq!(lows, [800, 1000, 1200, 1400]);
    let low = &report.bands[0];
    assert_eq!((low.high, low.n, low.clean), (999, 5, 5));
    assert_eq!(low.clean_rate, 1.0);
    assert!((low.lower_bound - 0.5655).abs() < 1e-3);
    let hard = &report.bands[2];
    assert_eq!((hard.n, hard.clean, hard.lower_bound), (6, 0, 0.0));
    assert_eq!(report.comfort_ceiling, Some(1000));
    Ok(())
}

#[tokio::test]
async fn no_band_above_half_means_no_ceiling() -> Result<()> {
    let pool = open_in_memory().await?;
    at_rating(&pool, 1000, 1, true).await?;
    at_rating(&pool, 1200, 4, false).await?;

    let report = topic_report(&pool, NOW).await?;

    assert_eq!(report.comfort_ceiling, None);
    assert_eq!(report.bands.len(), 2);
    Ok(())
}

#[tokio::test]
async fn an_override_replaces_the_level_and_is_the_prior_centre_for_topics() -> Result<()> {
    let pool = open_in_memory().await?;
    batch(&pool, "math", 1, &[(AC, 0)]).await?;
    let worked_out = topic_report(&pool, NOW).await?;
    assert_eq!(worked_out.level_source, LevelSource::Inferred);
    assert_eq!(worked_out.inferred_level, worked_out.level);

    set_level_override(&pool, Some(2400)).await?;
    let report = topic_report(&pool, NOW).await?;

    assert_eq!(report.level, 2400.0);
    assert_eq!(report.level_source, LevelSource::Override);
    assert_eq!(report.inferred_level, worked_out.level);
    let math = row(&report, "math");
    // One problem barely moves a topic off its prior centre.
    assert!(
        math.level > worked_out.level + 300.0,
        "level {}",
        math.level
    );
    assert_eq!(math.gap, 2400.0 - math.level);
    Ok(())
}
