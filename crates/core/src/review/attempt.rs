//! Grouping one problem's submissions into attempts.

use crate::tracker::VerdictClass;

/// One submission, reduced to what grouping needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub {
    /// Unix seconds.
    pub at: i64,
    pub class: VerdictClass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Accepted with fewer rejected submissions than the struggle threshold.
    Clean,
    /// Accepted after at least the threshold of rejected submissions.
    Struggled,
    /// No accepted submission.
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attempt {
    /// When it was decided: the AC, or the last rejected submission.
    pub at: i64,
    pub outcome: Outcome,
}

#[derive(Debug)]
struct Open {
    last: i64,
    rejected: u32,
    accepted: Option<i64>,
}

impl Open {
    fn close(&self, struggle_threshold: u32) -> Attempt {
        match self.accepted {
            Some(at) if self.rejected >= struggle_threshold => Attempt {
                at,
                outcome: Outcome::Struggled,
            },
            Some(at) => Attempt {
                at,
                outcome: Outcome::Clean,
            },
            None => Attempt {
                at: self.last,
                outcome: Outcome::Failed,
            },
        }
    }
}

/// Splits submissions (sorted by time) into attempts: runs with no gap over
/// `gap_secs` between non-ignored submissions. Compile errors, skipped and
/// pending submissions are ignored. Submissions after an attempt's first AC
/// still extend it but don't change its outcome.
pub fn attempts(subs: &[Sub], gap_secs: i64, struggle_threshold: u32) -> Vec<Attempt> {
    let mut done = Vec::new();
    let mut open: Option<Open> = None;
    for sub in subs {
        if sub.class == VerdictClass::Ignored {
            continue;
        }
        if let Some(current) = &open
            && sub.at - current.last > gap_secs
        {
            done.push(current.close(struggle_threshold));
            open = None;
        }
        let current = open.get_or_insert(Open {
            last: sub.at,
            rejected: 0,
            accepted: None,
        });
        current.last = sub.at;
        if current.accepted.is_none() {
            match sub.class {
                VerdictClass::Accepted => current.accepted = Some(sub.at),
                VerdictClass::Rejected => current.rejected += 1,
                VerdictClass::Ignored => {}
            }
        }
    }
    if let Some(current) = open {
        done.push(current.close(struggle_threshold));
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    use VerdictClass::{Accepted as AC, Ignored as CE, Rejected as WA};

    const GAP: i64 = 4 * 3600;

    fn subs(list: &[(i64, VerdictClass)]) -> Vec<Sub> {
        list.iter().map(|&(at, class)| Sub { at, class }).collect()
    }

    fn outcomes(list: &[(i64, VerdictClass)]) -> Vec<(i64, Outcome)> {
        attempts(&subs(list), GAP, 2)
            .into_iter()
            .map(|a| (a.at, a.outcome))
            .collect()
    }

    #[test]
    fn one_wrong_answer_is_a_slip_two_are_a_struggle() {
        assert_eq!(outcomes(&[(0, AC)]), [(0, Outcome::Clean)]);
        assert_eq!(outcomes(&[(0, WA), (60, AC)]), [(60, Outcome::Clean)]);
        assert_eq!(
            outcomes(&[(0, WA), (60, WA), (120, AC)]),
            [(120, Outcome::Struggled)]
        );
    }

    #[test]
    fn no_accepted_is_failed_at_the_last_submission() {
        assert_eq!(outcomes(&[(0, WA), (90, WA)]), [(90, Outcome::Failed)]);
    }

    #[test]
    fn a_gap_of_exactly_four_hours_stays_in_one_attempt() {
        assert_eq!(outcomes(&[(0, WA), (GAP, AC)]), [(GAP, Outcome::Clean)]);
        assert_eq!(
            outcomes(&[(0, WA), (GAP + 1, AC)]),
            [(0, Outcome::Failed), (GAP + 1, Outcome::Clean)]
        );
    }

    #[test]
    fn submissions_after_the_ac_do_not_change_the_outcome() {
        assert_eq!(
            outcomes(&[(0, AC), (60, WA), (120, WA)]),
            [(0, Outcome::Clean)]
        );
    }

    #[test]
    fn ignored_submissions_neither_count_nor_bridge_gaps() {
        assert!(outcomes(&[(0, CE), (60, CE)]).is_empty());
        assert_eq!(
            outcomes(&[(0, CE), (60, CE), (90, AC)]),
            [(90, Outcome::Clean)]
        );
        assert_eq!(
            outcomes(&[(0, WA), (GAP, CE), (GAP + 10, AC)]),
            [(0, Outcome::Failed), (GAP + 10, Outcome::Clean)]
        );
    }

    #[test]
    fn the_threshold_is_a_parameter() {
        let list = subs(&[(0, WA), (60, WA), (120, AC)]);
        assert_eq!(attempts(&list, GAP, 3)[0].outcome, Outcome::Clean);
        assert_eq!(attempts(&list, GAP, 1)[0].outcome, Outcome::Struggled);
    }
}
