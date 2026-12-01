//! Today's review queue.

use std::cmp::Ordering;

use super::schedule::{Review, State, interval_secs};
use crate::time::{end_of_local_day, local_day};

/// A problem the queue may pick, with its folded review.
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    pub problem_id: i64,
    pub review: &'a Review,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Queue {
    /// Problem ids to show today, most overdue first.
    pub picked: Vec<i64>,
    /// Due today but over the cap.
    pub more: usize,
    pub done_today: usize,
}

/// Picks today's reviews: Broken or Repaired problems due before the end of
/// the owner's local day, not retired, most overdue (relative to their
/// interval) first, capped at `cap` minus reviews already done today.
pub fn build_queue(
    candidates: &[Candidate<'_>],
    now: i64,
    utc_offset_secs: i32,
    cap: usize,
) -> Queue {
    let today = local_day(now, utc_offset_secs);
    let end = end_of_local_day(now, utc_offset_secs);
    let done_today = candidates
        .iter()
        .flat_map(|c| c.review.reviews.iter())
        .filter(|&&t| local_day(t, utc_offset_secs) == today)
        .count();

    let mut due: Vec<(Candidate<'_>, i64)> = candidates
        .iter()
        .filter(|c| !c.review.retired)
        .filter(|c| matches!(c.review.state, State::Broken | State::Repaired))
        .filter_map(|c| c.review.due.filter(|&d| d < end).map(|d| (*c, d)))
        .collect();
    due.sort_by(|a, b| compare(a, b, now));

    let room = cap.saturating_sub(done_today);
    let picked: Vec<i64> = due.iter().take(room).map(|(c, _)| c.problem_id).collect();
    Queue {
        more: due.len() - picked.len(),
        picked,
        done_today,
    }
}

/// Overdue ratio `(now - due) / interval`, descending, compared exactly by
/// cross-multiplying; then Broken before Repaired, lower step, lower id.
fn compare(a: &(Candidate<'_>, i64), b: &(Candidate<'_>, i64), now: i64) -> Ordering {
    let (ca, da) = a;
    let (cb, db) = b;
    let ra = i128::from(now - da) * i128::from(interval_secs(cb.review.step));
    let rb = i128::from(now - db) * i128::from(interval_secs(ca.review.step));
    rb.cmp(&ra)
        .then_with(|| rank(ca.review.state).cmp(&rank(cb.review.state)))
        .then_with(|| ca.review.step.cmp(&cb.review.step))
        .then_with(|| ca.problem_id.cmp(&cb.problem_id))
}

fn rank(state: State) -> u8 {
    match state {
        State::Broken => 0,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::attempt::Outcome;
    use crate::review::schedule::{Event, fold};

    const DAY: i64 = 86_400;
    /// 2023-11-14T22:13:20Z.
    const T0: i64 = 1_700_000_000;

    fn broken_at(at: i64) -> Review {
        fold(&[(at, Event::Attempt(Outcome::Failed))])
    }

    fn ids(reviews: &[Review]) -> Vec<Candidate<'_>> {
        reviews
            .iter()
            .enumerate()
            .map(|(i, review)| Candidate {
                problem_id: i as i64 + 1,
                review,
            })
            .collect()
    }

    #[test]
    fn picks_due_problems_most_overdue_first_up_to_the_cap() {
        let reviews = [
            broken_at(T0 - 4 * DAY),  // due 1 day ago
            broken_at(T0 - 10 * DAY), // due 7 days ago
            broken_at(T0 - 3 * DAY),  // due now
            broken_at(T0 - 6 * DAY),  // due 3 days ago
            broken_at(T0),            // due in 3 days
        ];
        let q = build_queue(&ids(&reviews), T0, 0, 3);
        assert_eq!(q.picked, [2, 4, 1]);
        assert_eq!(q.more, 1);
        assert_eq!(q.done_today, 0);
    }

    #[test]
    fn due_later_today_counts_but_tomorrow_does_not() {
        // UTC+5:30: T0 is 03:43 local, so the local day ends 20h16m later.
        let ist = 19_800;
        let end = end_of_local_day(T0, ist);
        let today = broken_at(end - 1 - 3 * DAY);
        let tomorrow = broken_at(end - 3 * DAY);
        let q = build_queue(&ids(&[today, tomorrow]), T0, ist, 3);
        assert_eq!(q.picked, [1]);
        assert_eq!(q.more, 0);
    }

    #[test]
    fn reviews_done_today_use_up_the_cap() {
        let mut reviewed = broken_at(T0 - 10 * DAY);
        reviewed.reviews.push(T0 - 60);
        let reviews = [reviewed, broken_at(T0 - 5 * DAY), broken_at(T0 - 4 * DAY)];
        let q = build_queue(&ids(&reviews), T0, 0, 2);
        assert_eq!(q.done_today, 1);
        assert_eq!(q.picked.len(), 1);
        assert_eq!(q.more, 2);
    }

    #[test]
    fn retired_mastered_and_untracked_are_left_out() {
        let mut retired = broken_at(T0 - 10 * DAY);
        retired.retired = true;
        let untracked = fold(&[(T0 - 10 * DAY, Event::Attempt(Outcome::Clean))]);
        let mut mastered = broken_at(T0 - 10 * DAY);
        mastered.state = State::Mastered;
        let q = build_queue(&ids(&[retired, untracked, mastered]), T0, 0, 3);
        assert!(q.picked.is_empty());
        assert_eq!(q.more, 0);
    }

    #[test]
    fn ties_go_to_broken_then_lower_id() {
        let a = broken_at(T0 - 3 * DAY);
        let mut b = broken_at(T0 - 3 * DAY);
        b.state = State::Repaired;
        let c = broken_at(T0 - 3 * DAY);
        let q = build_queue(&ids(&[b, a, c]), T0, 0, 3);
        assert_eq!(q.picked, [2, 3, 1]);
    }
}
