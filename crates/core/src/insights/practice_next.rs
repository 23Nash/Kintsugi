//! Practice next: unsolved catalogue problems just above a weak topic's level.

use serde::Serialize;

use super::TopicRow;
use super::tags::{Tag, classify};
use crate::practice::problem_page_url;
use crate::review::suggestions::Suggestion;
use crate::sync::codeforces::JUDGE;
use crate::{Pool, Result};

/// Topics offered, weakest first.
const TOPICS: usize = 2;
/// Problems offered per topic.
const PER_TOPIC: usize = 3;
/// The range spans this far above the topic's level, rounded to 100.
const SPAN: i64 = 200;

/// Problems to practice for one weak topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeNext {
    pub topic: String,
    pub problems: Vec<Suggestion>,
}

fn round100(level: f64) -> i64 {
    (level / 100.0).round() as i64 * 100
}

/// For the 2 weakest Weak topics in `topics` (already sorted weakest first):
/// up to 3 catalogue problems tagged with the topic, rated within
/// `[round100(level), round100(level) + 200]`, never submitted by the owner,
/// most solved first, then by external id.
pub async fn practice_next(pool: &Pool, topics: &[TopicRow]) -> Result<Vec<PracticeNext>> {
    let mut out = Vec::new();
    for row in topics.iter().filter(|t| t.weak).take(TOPICS) {
        let low = round100(row.level);
        let rows: Vec<(String, String, i64, i64, String, bool)> = sqlx::query_as(
            "SELECT ps.external_id, ps.name, ps.rating, ps.solved_count, ps.tags,
                    EXISTS (SELECT 1 FROM solution_folders sf
                            WHERE sf.judge = ps.judge AND sf.external_id = ps.external_id)
             FROM problemset ps
             WHERE ps.judge = ? AND ps.rating BETWEEN ? AND ?
               AND NOT EXISTS (SELECT 1 FROM problems p
                               JOIN submissions s ON s.problem_id = p.id
                               WHERE p.judge = ps.judge AND p.external_id = ps.external_id)
             ORDER BY ps.solved_count DESC, ps.external_id ASC",
        )
        .bind(JUDGE)
        .bind(low)
        .bind(low + SPAN)
        .fetch_all(pool)
        .await?;
        let mut problems = Vec::new();
        for (external_id, name, rating, solved_count, tags, started) in rows {
            if problems.len() == PER_TOPIC {
                break;
            }
            let raw: Vec<String> = serde_json::from_str(&tags).unwrap_or_default();
            if !raw
                .iter()
                .any(|t| matches!(classify(t), Tag::Topic(topic) if topic == row.topic))
            {
                continue;
            }
            let url = problem_page_url(pool, JUDGE, &external_id).await?;
            problems.push(Suggestion {
                judge: JUDGE.to_owned(),
                external_id,
                name,
                rating,
                solved_count,
                url,
                started,
            });
        }
        out.push(PracticeNext {
            topic: row.topic.clone(),
            problems,
        });
    }
    Ok(out)
}
