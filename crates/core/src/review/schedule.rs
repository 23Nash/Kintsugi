//! The review ladder: a pure fold over a problem's attempts and the owner's
//! actions, in time order. Defaults are provisional (ADR 0003).

use serde::Serialize;

use super::attempt::Outcome;

const DAY: i64 = 86_400;

/// Days between re-solves. Passing the last step means Mastered.
pub const LADDER_DAYS: [i64; 4] = [3, 10, 30, 90];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// A synced attempt.
    Attempt(Outcome),
    /// A failed or struggled attempt from before the tracking cutoff: history
    /// only. `solved` says whether it ended in an accepted submission.
    History {
        solved: bool,
    },
    /// The owner says they re-solved it (on the judge or on paper).
    Solved,
    /// The owner says they tried and failed.
    Failed,
    Skip,
    Unskip,
    /// Not before this time (unix seconds).
    Snooze(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    /// Never failed, or only solved: nothing to review.
    Untracked,
    Broken,
    Repaired,
    Mastered,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub state: State,
    /// Index into [`LADDER_DAYS`] of the next review.
    pub step: usize,
    /// When the next review is due; `None` when nothing is scheduled.
    pub due: Option<i64>,
    /// The last failure or counted review; the early-review rule measures from here.
    last: i64,
    pub failed_at: Option<i64>,
    /// The first repair. Kept after a later lapse, so history stays gold.
    pub repaired_at: Option<i64>,
    pub lapses: u32,
    pub retired: bool,
    /// Has any accepted attempt or a "solved" action.
    pub solved: bool,
    /// Times of counted reviews, for the daily cap.
    pub reviews: Vec<i64>,
}

impl Default for Review {
    fn default() -> Self {
        Self {
            state: State::Untracked,
            step: 0,
            due: None,
            last: 0,
            failed_at: None,
            repaired_at: None,
            lapses: 0,
            retired: false,
            solved: false,
            reviews: Vec::new(),
        }
    }
}

pub fn interval_secs(step: usize) -> i64 {
    LADDER_DAYS[step.min(LADDER_DAYS.len() - 1)] * DAY
}

/// Folds events, which must be sorted by time.
pub fn fold(events: &[(i64, Event)]) -> Review {
    let mut review = Review::default();
    for &(at, event) in events {
        review.apply(at, event);
    }
    review
}

impl Review {
    fn scheduled(&self) -> bool {
        matches!(self.state, State::Broken | State::Repaired)
    }

    /// A re-solve sooner than the threshold after the last failure or review
    /// is practice, not a review: a same-day or next-day upsolve never turns
    /// gold by itself. The threshold is 2 full days at step 0 (ADR 0006) and
    /// half the current interval at later steps.
    fn early(&self, at: i64) -> bool {
        let threshold = if self.step == 0 {
            2 * 86_400
        } else {
            interval_secs(self.step) / 2
        };
        at - self.last < threshold
    }

    fn apply(&mut self, at: i64, event: Event) {
        match event {
            Event::Attempt(Outcome::Clean) | Event::Solved => self.pass(at),
            Event::Attempt(Outcome::Struggled) => self.hard(at),
            Event::Attempt(Outcome::Failed) | Event::Failed => self.fail(at),
            Event::History { solved } => self.solved |= solved,
            Event::Skip => self.retired = true,
            Event::Unskip => self.retired = false,
            Event::Snooze(until) => {
                if let Some(due) = self.due {
                    self.due = Some(due.max(until));
                }
            }
        }
    }

    fn pass(&mut self, at: i64) {
        self.solved = true;
        if !self.scheduled() {
            return;
        }
        if self.early(at) {
            self.due = Some(at + interval_secs(self.step));
            return;
        }
        self.reviews.push(at);
        self.last = at;
        self.step += 1;
        if self.state == State::Broken {
            self.state = State::Repaired;
            self.repaired_at.get_or_insert(at);
        }
        if self.step >= LADDER_DAYS.len() {
            self.state = State::Mastered;
            self.due = None;
        } else {
            self.due = Some(at + interval_secs(self.step));
        }
    }

    /// Solved, but only after a struggle.
    fn hard(&mut self, at: i64) {
        self.solved = true;
        match self.state {
            State::Untracked => self.break_at(at),
            State::Broken | State::Repaired => {
                if !self.early(at) {
                    self.reviews.push(at);
                    self.last = at;
                }
                self.due = Some(at + interval_secs(self.step));
            }
            State::Mastered => self.fail(at),
        }
    }

    fn fail(&mut self, at: i64) {
        let was_reviewed = (self.scheduled() && !self.early(at)) || self.state == State::Mastered;
        if was_reviewed {
            self.reviews.push(at);
        }
        if self.state == State::Mastered || self.step > 0 || self.repaired_at.is_some() {
            self.lapses += 1;
        }
        self.break_at(at);
    }

    fn break_at(&mut self, at: i64) {
        self.state = State::Broken;
        self.step = 0;
        self.failed_at = Some(at);
        self.last = at;
        self.due = Some(at + interval_secs(0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Event::*;
    use Outcome::{Clean, Struggled};

    const T0: i64 = 1_700_000_000;

    fn days(n: i64) -> i64 {
        T0 + n * DAY
    }

    #[test]
    fn a_clean_first_solve_is_not_tracked() {
        let r = fold(&[(T0, Attempt(Clean))]);
        assert_eq!(r.state, State::Untracked);
        assert!(r.solved);
        assert_eq!(r.due, None);
    }

    #[test]
    fn a_pre_cutoff_failure_is_history() {
        let r = fold(&[(T0, History { solved: false })]);
        assert_eq!((r.state, r.due, r.solved), (State::Untracked, None, false));
        let r = fold(&[(T0, History { solved: true })]);
        assert_eq!((r.state, r.due, r.solved), (State::Untracked, None, true));
    }

    #[test]
    fn a_failure_breaks_the_problem_due_in_three_days() {
        let r = fold(&[(T0, Attempt(Outcome::Failed))]);
        assert_eq!(r.state, State::Broken);
        assert_eq!((r.step, r.due, r.failed_at), (0, Some(days(3)), Some(T0)));
        assert!(!r.solved);
    }

    #[test]
    fn a_struggled_first_solve_is_broken_too() {
        let r = fold(&[(T0, Attempt(Struggled))]);
        assert_eq!(r.state, State::Broken);
        assert!(r.solved);
    }

    #[test]
    fn an_upsolve_the_same_day_or_next_day_stays_broken() {
        for later in [3600, DAY, DAY + DAY / 2 - 1] {
            let r = fold(&[(T0, Attempt(Outcome::Failed)), (T0 + later, Attempt(Clean))]);
            assert_eq!(r.state, State::Broken, "{later}");
            assert_eq!(r.step, 0);
            assert_eq!(r.due, Some(T0 + later + 3 * DAY));
            assert!(r.reviews.is_empty());
        }
    }

    #[test]
    fn a_clean_upsolve_two_days_later_repairs_it() {
        let r = fold(&[(T0, Attempt(Outcome::Failed)), (days(2), Attempt(Clean))]);
        assert_eq!(r.state, State::Repaired);
        assert_eq!((r.step, r.due), (1, Some(days(12))));
        assert_eq!(r.repaired_at, Some(days(2)));
        assert_eq!(r.reviews, [days(2)]);
    }

    #[test]
    fn four_clean_reviews_master_it() {
        let r = fold(&[
            (T0, Attempt(Outcome::Failed)),
            (days(3), Solved),
            (days(13), Solved),
            (days(43), Solved),
            (days(133), Solved),
        ]);
        assert_eq!(r.state, State::Mastered);
        assert_eq!(r.due, None);
        assert_eq!(r.reviews.len(), 4);
    }

    #[test]
    fn a_hard_review_keeps_the_step() {
        let r = fold(&[
            (T0, Attempt(Outcome::Failed)),
            (days(3), Solved),
            (days(13), Attempt(Struggled)),
        ]);
        assert_eq!(r.state, State::Repaired);
        assert_eq!((r.step, r.due), (1, Some(days(23))));
    }

    #[test]
    fn a_failed_review_resets_counts_a_lapse_and_keeps_the_gold() {
        let r = fold(&[
            (T0, Attempt(Outcome::Failed)),
            (days(3), Solved),
            (days(13), Failed),
        ]);
        assert_eq!(r.state, State::Broken);
        assert_eq!((r.step, r.due), (0, Some(days(16))));
        assert_eq!(r.lapses, 1);
        assert_eq!(r.repaired_at, Some(days(3)));
        assert_eq!(r.reviews, [days(3), days(13)]);
    }

    #[test]
    fn failing_again_before_any_repair_is_not_a_lapse() {
        let r = fold(&[
            (T0, Attempt(Outcome::Failed)),
            (days(3), Attempt(Outcome::Failed)),
        ]);
        assert_eq!(r.lapses, 0);
        assert_eq!(r.due, Some(days(6)));
    }

    #[test]
    fn a_failure_after_mastery_breaks_it_again() {
        let mut events = vec![
            (T0, Attempt(Outcome::Failed)),
            (days(3), Solved),
            (days(13), Solved),
            (days(43), Solved),
            (days(133), Solved),
        ];
        events.push((days(300), Attempt(Outcome::Failed)));
        let r = fold(&events);
        assert_eq!(r.state, State::Broken);
        assert_eq!(r.lapses, 1);
    }

    #[test]
    fn snooze_never_moves_due_earlier() {
        let later = fold(&[(T0, Attempt(Outcome::Failed)), (T0 + 1, Snooze(days(5)))]);
        assert_eq!(later.due, Some(days(5)));
        let earlier = fold(&[(T0, Attempt(Outcome::Failed)), (T0 + 1, Snooze(days(1)))]);
        assert_eq!(earlier.due, Some(days(3)));
        let untracked = fold(&[(T0, Snooze(days(5)))]);
        assert_eq!(untracked.due, None);
    }

    #[test]
    fn skip_retires_and_unskip_restores() {
        let skipped = fold(&[(T0, Attempt(Outcome::Failed)), (T0 + 1, Skip)]);
        assert!(skipped.retired);
        assert_eq!(skipped.state, State::Broken);
        let back = fold(&[
            (T0, Attempt(Outcome::Failed)),
            (T0 + 1, Skip),
            (T0 + 2, Unskip),
        ]);
        assert!(!back.retired);
    }

    #[test]
    fn folding_is_deterministic() {
        let events = [
            (T0, Attempt(Outcome::Failed)),
            (days(2), Attempt(Clean)),
            (days(9), Snooze(days(20))),
        ];
        assert_eq!(fold(&events), fold(&events));
    }
}
