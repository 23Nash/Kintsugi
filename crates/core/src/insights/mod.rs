//! Insights: how the owner does per topic, worked out from first attempts.
//!
//! Nothing here is stored. Every read recomputes from the submissions, the
//! catalogue and the owner's actions, like reviews do.

pub mod bands;
pub mod practice_next;
pub mod solver;
pub mod tags;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;

use crate::review::attempt::{Outcome, Sub, attempts};
use crate::review::suggestions::catalogue_fetched_at;
use crate::settings::get_settings;
use crate::sync::codeforces::JUDGE;
use crate::tracker::Verdict;
use crate::{Pool, Result};
use bands::{Band, bands, comfort_ceiling};
use practice_next::{PracticeNext, practice_next};
use solver::{OVERALL_CENTRE, OVERALL_SIGMA, Point, TOPIC_SIGMA, solve};
use tags::{Tag, classify};

/// A topic needs this many problems before its level is shown as an estimate.
const MIN_PROBLEMS: usize = 3;
/// A topic is weak when its level plus error is this far under the overall level.
const WEAK_MARGIN: f64 = 50.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelSource {
    Inferred,
    Override,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicRow {
    pub topic: String,
    pub level: f64,
    pub se: f64,
    /// Problems behind the estimate.
    pub n: usize,
    pub n_eff: f64,
    /// Overall level minus this topic's level.
    pub gap: f64,
    pub weak: bool,
    pub enough_data: bool,
}

/// Problems the report did not use, by reason.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftOut {
    /// On the judge's list but with no rating.
    pub unrated: usize,
    /// A Codeforces problem missing from the catalogue, such as a gym problem.
    pub not_in_catalogue: usize,
    /// Not on Codeforces.
    pub other_judge: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicReport {
    /// The level in force: the owner's override, else the worked-out one.
    pub level: f64,
    pub level_source: LevelSource,
    /// The level worked out from first attempts, whether or not it is overridden.
    pub inferred_level: f64,
    /// Weakest first; topics without enough data last.
    pub topics: Vec<TopicRow>,
    /// Results per 200-point band, lowest first; empty bands are omitted.
    pub bands: Vec<Band>,
    /// Start of the highest band with a Wilson lower bound of at least 0.5.
    pub comfort_ceiling: Option<i64>,
    /// Problems to practice for the 2 weakest Weak topics.
    pub practice_next: Vec<PracticeNext>,
    pub left_out: LeftOut,
    /// Distinct catalogue tags with no topic, ignoring the dropped ones.
    pub unmapped_tags: usize,
    /// When the problem list was last fetched; `None` if never.
    pub catalogue_fetched_at: Option<String>,
}

/// A problem's first attempt, reduced to what the model needs.
struct First {
    rating: f64,
    score: f64,
    clean: bool,
    at: i64,
    topics: BTreeSet<&'static str>,
}

type ProblemRow = (i64, String, Option<i64>, Option<String>);

/// The report as of `now` (unix seconds). Only Codeforces problems count, and
/// the tracking cutoff does not apply: the whole history informs the levels.
pub async fn topic_report(pool: &Pool, now: i64) -> Result<TopicReport> {
    let settings = get_settings(pool).await?;
    let threshold = u32::try_from(settings.struggle_threshold).unwrap_or(2);

    let problems: Vec<ProblemRow> = sqlx::query_as(
        "SELECT p.id, p.judge, p.rating, ps.tags
         FROM problems p
         LEFT JOIN problemset ps ON ps.judge = p.judge AND ps.external_id = p.external_id",
    )
    .fetch_all(pool)
    .await?;
    let subs: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT problem_id, unixepoch(submitted_at), verdict FROM submissions
         ORDER BY problem_id, submitted_at, id",
    )
    .fetch_all(pool)
    .await?;
    let editorials: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT problem_id, unixepoch(created_at) FROM owner_actions WHERE reason = 'editorial'",
    )
    .fetch_all(pool)
    .await?;

    let mut by_problem: HashMap<i64, Vec<Sub>> = HashMap::new();
    for (problem_id, at, verdict) in subs {
        by_problem.entry(problem_id).or_default().push(Sub {
            at,
            class: Verdict::from_db(&verdict)?.class(),
        });
    }
    let mut editorial_at: HashMap<i64, Vec<i64>> = HashMap::new();
    for (problem_id, at) in editorials {
        editorial_at.entry(problem_id).or_default().push(at);
    }

    let mut left_out = LeftOut::default();
    let mut unmapped = BTreeSet::new();
    let mut firsts = Vec::new();
    for (id, judge, rating, tags_json) in problems {
        let Some(list) = by_problem.get(&id) else {
            continue;
        };
        let Some(first) = attempts(list, settings.session_gap_secs, threshold)
            .into_iter()
            .next()
        else {
            continue;
        };
        if judge != JUDGE {
            left_out.other_judge += 1;
            continue;
        }
        let Some(tags_json) = tags_json else {
            left_out.not_in_catalogue += 1;
            continue;
        };
        let Some(rating) = rating else {
            left_out.unrated += 1;
            continue;
        };
        let raw_tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
        let mut topics = BTreeSet::new();
        for raw in &raw_tags {
            match classify(raw) {
                Tag::Topic(topic) => {
                    topics.insert(topic);
                }
                Tag::Dropped => {}
                Tag::Unknown => {
                    unmapped.insert(raw.clone());
                }
            }
        }
        let read_editorial_first = first.outcome != Outcome::Failed
            && editorial_at
                .get(&id)
                .is_some_and(|list| list.iter().any(|&at| at < first.at));
        let score = match first.outcome {
            _ if read_editorial_first => 0.0,
            Outcome::Clean => 1.0,
            Outcome::Struggled => 0.5,
            Outcome::Failed => 0.0,
        };
        firsts.push(First {
            rating: rating as f64,
            score,
            clean: score == 1.0,
            at: first.at,
            topics,
        });
    }

    let point = |f: &First| Point {
        rating: f.rating,
        score: f.score,
        age_days: (now - f.at) as f64 / 86_400.0,
    };
    let all: Vec<Point> = firsts.iter().map(point).collect();
    let inferred_level = solve(&all, OVERALL_CENTRE, OVERALL_SIGMA).level;
    let (level, level_source) = match settings.level_override {
        Some(chosen) => (chosen as f64, LevelSource::Override),
        None => (inferred_level, LevelSource::Inferred),
    };

    let mut grouped: BTreeMap<&str, Vec<Point>> = BTreeMap::new();
    for f in &firsts {
        for topic in &f.topics {
            grouped.entry(topic).or_default().push(point(f));
        }
    }
    let mut topics: Vec<TopicRow> = grouped
        .into_iter()
        .map(|(topic, points)| {
            let estimate = solve(&points, level, TOPIC_SIGMA);
            let n = points.len();
            let enough_data = n >= MIN_PROBLEMS;
            TopicRow {
                topic: topic.to_owned(),
                level: estimate.level,
                se: estimate.se,
                n,
                n_eff: estimate.n_eff,
                gap: level - estimate.level,
                weak: enough_data && estimate.level + estimate.se < level - WEAK_MARGIN,
                enough_data,
            }
        })
        .collect();
    topics.sort_by(|a, b| {
        b.enough_data
            .cmp(&a.enough_data)
            .then((a.level + a.se).total_cmp(&(b.level + b.se)))
    });

    let band_list = bands(
        &firsts
            .iter()
            .map(|f| (f.rating as i64, f.clean))
            .collect::<Vec<_>>(),
    );
    let ceiling = comfort_ceiling(&band_list);

    let practice_next = practice_next(pool, &topics).await?;

    Ok(TopicReport {
        level,
        level_source,
        inferred_level,
        topics,
        bands: band_list,
        comfort_ceiling: ceiling,
        practice_next,
        left_out,
        unmapped_tags: unmapped.len(),
        catalogue_fetched_at: catalogue_fetched_at(pool).await?,
    })
}
