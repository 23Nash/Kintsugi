//! Local runs: compile a Solution folder's source once and run every Sample test.
//! A run reads the folder and the build dir only; it never touches the database,
//! so it cannot change a problem's state.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;

use super::folder::Folder;
use super::toolchain::Toolchain;
use crate::Result;

/// Every test is stopped after this long.
pub const WALL_LIMIT: Duration = Duration::from_secs(10);

/// How one Sample test went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TestStatus {
    /// Tokens match, within the problem's time limit.
    Pass,
    /// Tokens match, over the problem's time limit.
    Slow,
    /// Tokens differ.
    Fail,
    /// The program exited with a non-zero status.
    RuntimeError,
    /// The wall limit stopped the program.
    Timeout,
    /// There is an `N.in` but no `N.out`.
    NoExpected,
}

/// One Sample test's result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestResult {
    pub number: u32,
    pub status: TestStatus,
    pub input: String,
    /// `None` when the `.out` file is missing.
    pub expected: Option<String>,
    pub actual: String,
    pub stderr: String,
    pub elapsed_ms: u64,
}

/// What one run of a folder produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RunReport {
    /// The compiler's output.
    CompileError {
        output: String,
    },
    Results {
        results: Vec<TestResult>,
    },
    /// Interactive and file-input problems cannot run against Sample tests.
    RunsDisabled {
        reason: String,
    },
}

impl RunReport {
    /// The report for a folder whose runs are off, if they are.
    pub fn disabled_for(folder: &Folder) -> Option<Self> {
        folder
            .runs_off_reason
            .as_ref()
            .map(|reason| Self::RunsDisabled {
                reason: reason.clone(),
            })
    }
}

/// A report with the folder it belongs to; the payload of `practice://run`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderReport {
    pub folder_id: i64,
    pub report: RunReport,
}

/// Where a folder's compiled classes go: the app cache dir, never the Solution folder.
pub fn build_dir(cache_dir: &Path, folder_id: i64) -> PathBuf {
    cache_dir.join("build").join(folder_id.to_string())
}

/// Judges compare tokens split on ASCII whitespace.
pub fn tokens_equal(expected: &str, actual: &str) -> bool {
    expected
        .split_ascii_whitespace()
        .eq(actual.split_ascii_whitespace())
}

/// The numbers of the `N.in` files, ascending.
async fn test_numbers(dir: &Path) -> Result<Vec<u32>> {
    let mut numbers = Vec::new();
    let mut entries = tokio::fs::read_dir(dir).await?;
    while let Some(entry) = entries.next_entry().await? {
        let name = entry.file_name();
        let number = name
            .to_str()
            .and_then(|n| n.strip_suffix(".in"))
            .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|n| n.parse::<u32>().ok());
        if let Some(number) = number {
            numbers.push(number);
        }
    }
    numbers.sort_unstable();
    Ok(numbers)
}

async fn read_text(path: &Path) -> Result<Option<String>> {
    match tokio::fs::read(path).await {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Compiles the folder's source into `build_dir` once, then runs every `N.in`
/// in numeric order with a 10 s wall limit.
pub async fn run_folder<T: Toolchain>(
    folder: &Folder,
    toolchain: &T,
    build_dir: &Path,
) -> Result<RunReport> {
    if let Some(disabled) = RunReport::disabled_for(folder) {
        return Ok(disabled);
    }
    let dir = Path::new(&folder.path);
    let class = Path::new(&folder.source_file)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("Main")
        .to_owned();

    // A fresh build dir, so a class from an older compile never runs.
    match tokio::fs::remove_dir_all(build_dir).await {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
        _ => {}
    }
    tokio::fs::create_dir_all(build_dir).await?;
    let compiled = toolchain
        .compile(&dir.join(&folder.source_file), build_dir)
        .await?;
    if !compiled.success {
        return Ok(RunReport::CompileError {
            output: compiled.output,
        });
    }

    let mut results = Vec::new();
    for number in test_numbers(dir).await? {
        let input = read_text(&dir.join(format!("{number}.in")))
            .await?
            .unwrap_or_default();
        let expected = read_text(&dir.join(format!("{number}.out"))).await?;
        let output = toolchain.run(build_dir, &class, &input, WALL_LIMIT).await?;
        let status = if output.killed {
            TestStatus::Timeout
        } else if output.exit_code != Some(0) {
            TestStatus::RuntimeError
        } else {
            match &expected {
                None => TestStatus::NoExpected,
                Some(expected) if !tokens_equal(expected, &output.stdout) => TestStatus::Fail,
                Some(_) => match folder.time_limit_ms {
                    Some(limit) if i64::try_from(output.elapsed_ms).unwrap_or(i64::MAX) > limit => {
                        TestStatus::Slow
                    }
                    _ => TestStatus::Pass,
                },
            }
        };
        results.push(TestResult {
            number,
            status,
            input,
            expected,
            actual: output.stdout,
            stderr: output.stderr,
            elapsed_ms: output.elapsed_ms,
        });
    }
    Ok(RunReport::Results { results })
}

/// The latest report per folder, in memory only.
#[derive(Debug, Default)]
pub struct Reports {
    latest: Mutex<HashMap<i64, RunReport>>,
}

impl Reports {
    pub fn set(&self, folder_id: i64, report: RunReport) {
        if let Ok(mut latest) = self.latest.lock() {
            latest.insert(folder_id, report);
        }
    }

    pub fn get(&self, folder_id: i64) -> Option<RunReport> {
        self.latest
            .lock()
            .ok()
            .and_then(|latest| latest.get(&folder_id).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_ignore_extra_spaces_and_line_breaks() {
        assert!(tokens_equal("1 2\n3\n", "1\r\n2   3"));
        assert!(tokens_equal("", "  \n"));
        assert!(!tokens_equal("1 2", "1 2 3"));
        assert!(!tokens_equal("12", "1 2"));
        assert!(!tokens_equal("Yes", "yes"));
    }

    #[test]
    fn the_build_dir_sits_under_the_cache_dir_keyed_by_folder() {
        assert_eq!(
            build_dir(Path::new("cache"), 7),
            Path::new("cache").join("build").join("7")
        );
    }

    #[test]
    fn reports_keep_only_the_latest_per_folder() {
        let reports = Reports::default();
        assert_eq!(reports.get(1), None);
        reports.set(
            1,
            RunReport::CompileError {
                output: "old".into(),
            },
        );
        reports.set(
            1,
            RunReport::CompileError {
                output: "new".into(),
            },
        );
        assert_eq!(
            reports.get(1),
            Some(RunReport::CompileError {
                output: "new".into()
            })
        );
        assert_eq!(reports.get(2), None);
    }

    #[test]
    fn a_report_serialises_with_a_kind_tag() {
        let json = serde_json::to_value(RunReport::RunsDisabled {
            reason: "interactive".into(),
        })
        .unwrap();
        assert_eq!(json["kind"], "runsDisabled");
        assert_eq!(json["reason"], "interactive");
        let json = serde_json::to_value(TestStatus::RuntimeError).unwrap();
        assert_eq!(json, "runtimeError");
    }
}
