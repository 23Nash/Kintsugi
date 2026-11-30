//! Tracker domain: judges, problems, submissions and their verdicts.

pub mod problems;
pub mod submissions;
pub mod verdict;

pub use problems::NewProblem;
pub use submissions::{ImportSummary, ImportedSubmission, import_submissions};
pub use verdict::{Verdict, VerdictClass};
