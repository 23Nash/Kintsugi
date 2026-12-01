//! Verdict kinds and how each judge's strings map onto them.

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// The verdict kinds the UI shows. Keys match `VerdictBadge` in `src/ui/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Accepted,
    Wrong,
    Time,
    Memory,
    Runtime,
    Compile,
    Pending,
    Other,
}

/// How a verdict counts when grouping submissions into attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictClass {
    Accepted,
    /// A wrong solution: WA, TLE, MLE, RE, hacked.
    Rejected,
    /// Says nothing about the solution: compile errors, skipped, pending, judge errors.
    Ignored,
}

const ALL: [Verdict; 8] = [
    Verdict::Accepted,
    Verdict::Wrong,
    Verdict::Time,
    Verdict::Memory,
    Verdict::Runtime,
    Verdict::Compile,
    Verdict::Pending,
    Verdict::Other,
];

impl Verdict {
    /// The key stored in `submissions.verdict`.
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Accepted => "accepted",
            Verdict::Wrong => "wrong",
            Verdict::Time => "time",
            Verdict::Memory => "memory",
            Verdict::Runtime => "runtime",
            Verdict::Compile => "compile",
            Verdict::Pending => "pending",
            Verdict::Other => "other",
        }
    }

    pub fn from_db(key: &str) -> Result<Self> {
        ALL.into_iter()
            .find(|v| v.as_str() == key)
            .ok_or_else(|| Error::Validation {
                message: format!("unknown verdict {key:?}"),
                field: Some("verdict".into()),
            })
    }

    pub fn class(self) -> VerdictClass {
        match self {
            Verdict::Accepted => VerdictClass::Accepted,
            Verdict::Wrong | Verdict::Time | Verdict::Memory | Verdict::Runtime => {
                VerdictClass::Rejected
            }
            Verdict::Compile | Verdict::Pending | Verdict::Other => VerdictClass::Ignored,
        }
    }

    /// Maps a Codeforces `verdict` field. Absent means still judging.
    pub fn from_codeforces(raw: Option<&str>) -> Self {
        match raw {
            None | Some("TESTING") => Verdict::Pending,
            Some("OK") => Verdict::Accepted,
            Some("WRONG_ANSWER" | "PRESENTATION_ERROR" | "PARTIAL" | "CHALLENGED" | "REJECTED") => {
                Verdict::Wrong
            }
            Some("TIME_LIMIT_EXCEEDED" | "IDLENESS_LIMIT_EXCEEDED") => Verdict::Time,
            Some("MEMORY_LIMIT_EXCEEDED") => Verdict::Memory,
            Some("RUNTIME_ERROR" | "SECURITY_VIOLATED") => Verdict::Runtime,
            Some("COMPILATION_ERROR") => Verdict::Compile,
            Some(_) => Verdict::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip_and_match_serde() {
        for v in ALL {
            assert_eq!(Verdict::from_db(v.as_str()).unwrap(), v);
            assert_eq!(serde_json::to_value(v).unwrap(), v.as_str());
        }
        assert!(Verdict::from_db("nope").is_err());
    }

    #[test]
    fn maps_every_codeforces_string() {
        let cases = [
            (None, Verdict::Pending),
            (Some("TESTING"), Verdict::Pending),
            (Some("OK"), Verdict::Accepted),
            (Some("WRONG_ANSWER"), Verdict::Wrong),
            (Some("PRESENTATION_ERROR"), Verdict::Wrong),
            (Some("PARTIAL"), Verdict::Wrong),
            (Some("CHALLENGED"), Verdict::Wrong),
            (Some("REJECTED"), Verdict::Wrong),
            (Some("TIME_LIMIT_EXCEEDED"), Verdict::Time),
            (Some("IDLENESS_LIMIT_EXCEEDED"), Verdict::Time),
            (Some("MEMORY_LIMIT_EXCEEDED"), Verdict::Memory),
            (Some("RUNTIME_ERROR"), Verdict::Runtime),
            (Some("SECURITY_VIOLATED"), Verdict::Runtime),
            (Some("COMPILATION_ERROR"), Verdict::Compile),
            (Some("SKIPPED"), Verdict::Other),
            (Some("FAILED"), Verdict::Other),
            (Some("CRASHED"), Verdict::Other),
            (Some("INPUT_PREPARATION_CRASHED"), Verdict::Other),
            (Some("SOMETHING_NEW"), Verdict::Other),
        ];
        for (raw, expected) in cases {
            assert_eq!(Verdict::from_codeforces(raw), expected, "{raw:?}");
        }
    }

    #[test]
    fn classes() {
        use VerdictClass::*;
        let expected = [
            Accepted, Rejected, Rejected, Rejected, Rejected, Ignored, Ignored, Ignored,
        ];
        for (v, class) in ALL.into_iter().zip(expected) {
            assert_eq!(v.class(), class, "{v:?}");
        }
    }
}
