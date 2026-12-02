//! Local runs against a scripted fake toolchain. No JDK is needed.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use tracker_core::practice::{
    CompileOutcome, Folder, RunOutput, RunReport, TestStatus, Toolchain, WALL_LIMIT, run_folder,
};

#[path = "../src/test_dir.rs"]
mod test_dir;

use test_dir::unique_dir;
use tracker_core::Result as CoreResult;

fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{error:?}"),
    }
}

type Script = Box<dyn Fn(&str) -> RunOutput + Send + Sync>;

/// Answers `compile` and `run` from a script and records what it was asked.
struct Fake {
    compile: CompileOutcome,
    script: Script,
    compiles: Mutex<Vec<(PathBuf, PathBuf)>>,
    runs: Mutex<Vec<(String, String, Duration)>>,
}

impl Fake {
    fn new(compile_ok: bool, script: impl Fn(&str) -> RunOutput + Send + Sync + 'static) -> Self {
        Self {
            compile: CompileOutcome {
                success: compile_ok,
                output: if compile_ok {
                    String::new()
                } else {
                    "Main.java:3: error: ';' expected".to_owned()
                },
            },
            script: Box::new(script),
            compiles: Mutex::default(),
            runs: Mutex::default(),
        }
    }
}

impl Toolchain for Fake {
    async fn compile(&self, source: &Path, build_dir: &Path) -> CoreResult<CompileOutcome> {
        ok(self.compiles.lock()).push((source.to_path_buf(), build_dir.to_path_buf()));
        Ok(self.compile.clone())
    }

    async fn run(
        &self,
        _build_dir: &Path,
        class: &str,
        stdin: &str,
        wall_limit: Duration,
    ) -> CoreResult<RunOutput> {
        ok(self.runs.lock()).push((class.to_owned(), stdin.to_owned(), wall_limit));
        Ok((self.script)(stdin))
    }
}

fn output(stdout: &str) -> RunOutput {
    RunOutput {
        stdout: stdout.to_owned(),
        stderr: String::new(),
        exit_code: Some(0),
        elapsed_ms: 50,
        killed: false,
    }
}

fn folder(dir: &Path, partial: impl FnOnce(&mut Folder)) -> Folder {
    let mut folder = Folder {
        id: 7,
        judge: "codeforces".into(),
        external_id: "1950/C".into(),
        name: "Clock Conversion".into(),
        url: "https://codeforces.com/contest/1950/problem/C".into(),
        path: dir.to_string_lossy().into_owned(),
        source_file: "Main.java".into(),
        time_limit_ms: Some(1000),
        memory_limit_mb: Some(256),
        interactive: false,
        input_kind: "stdin".into(),
        output_kind: "stdout".into(),
        runs_off_reason: None,
        created_at: "2026-12-02T10:00:00.000Z".into(),
    };
    partial(&mut folder);
    folder
}

fn write(dir: &Path, name: &str, text: &str) {
    ok(std::fs::write(dir.join(name), text));
}

fn results(report: RunReport) -> Vec<tracker_core::practice::TestResult> {
    match report {
        RunReport::Results { results } => results,
        other => panic!("expected results, got {other:?}"),
    }
}

#[tokio::test]
async fn compiles_once_and_runs_tests_in_numeric_order_with_the_wall_limit() {
    let dir = ok(unique_dir("run-order"));
    for n in [10, 2, 1] {
        write(&dir, &format!("{n}.in"), &format!("in{n}"));
        write(&dir, &format!("{n}.out"), &format!("in{n}"));
    }
    write(&dir, "notes.in", "ignored");
    write(&dir, "3.txt", "ignored");
    let build = dir.join("build-elsewhere");
    let fake = Fake::new(true, |stdin| output(stdin));

    let report = ok(run_folder(&folder(&dir, |_| {}), &fake, &build).await);

    let numbers: Vec<u32> = results(report).iter().map(|r| r.number).collect();
    assert_eq!(numbers, [1, 2, 10]);
    let compiles = ok(fake.compiles.lock());
    assert_eq!(compiles.len(), 1);
    assert_eq!(compiles[0].0, dir.join("Main.java"));
    assert_eq!(compiles[0].1, build);
    let runs = ok(fake.runs.lock());
    let inputs: Vec<&str> = runs.iter().map(|r| r.1.as_str()).collect();
    assert_eq!(inputs, ["in1", "in2", "in10"]);
    assert!(
        runs.iter()
            .all(|r| r.0 == "Main" && r.2 == Duration::from_secs(10))
    );
    assert_eq!(WALL_LIMIT, Duration::from_secs(10));
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn nothing_is_written_to_the_solution_folder() {
    let dir = ok(unique_dir("run-clean"));
    write(&dir, "1.in", "x");
    write(&dir, "1.out", "x");
    let build = ok(unique_dir("run-clean-build")).join("7");
    let fake = Fake::new(true, |stdin| output(stdin));

    ok(run_folder(&folder(&dir, |_| {}), &fake, &build).await);

    let mut names: Vec<String> = ok(std::fs::read_dir(&dir))
        .map(|e| ok(e).file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["1.in", "1.out"]);
    assert!(build.is_dir());
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn each_status_comes_from_the_run_and_the_comparison() {
    let dir = ok(unique_dir("run-status"));
    for n in 1..=7 {
        write(&dir, &format!("{n}.in"), &n.to_string());
    }
    for n in [1, 2, 3, 4, 5, 6] {
        write(&dir, &format!("{n}.out"), "ok");
    }
    // 1 pass (spacing differs), 2 slow, 3 fail, 4 runtime error, 5 timeout,
    // 6 pass with expected, 7 has no .out.
    let fake = Fake::new(true, |stdin| match stdin {
        "1" => output("  ok \n\n"),
        "2" => RunOutput {
            elapsed_ms: 1500,
            ..output("ok")
        },
        "3" => output("nope"),
        "4" => RunOutput {
            exit_code: Some(1),
            stderr: "Exception in thread main".into(),
            ..output("ok")
        },
        "5" => RunOutput {
            exit_code: None,
            killed: true,
            elapsed_ms: 10_000,
            ..output("")
        },
        "6" => output("ok"),
        _ => output("whatever"),
    });
    let build = dir.join("b");

    let list = results(ok(run_folder(&folder(&dir, |_| {}), &fake, &build).await));

    let statuses: Vec<TestStatus> = list.iter().map(|r| r.status).collect();
    assert_eq!(
        statuses,
        [
            TestStatus::Pass,
            TestStatus::Slow,
            TestStatus::Fail,
            TestStatus::RuntimeError,
            TestStatus::Timeout,
            TestStatus::Pass,
            TestStatus::NoExpected,
        ]
    );
    assert_eq!(list[2].input, "3");
    assert_eq!(list[2].expected.as_deref(), Some("ok"));
    assert_eq!(list[2].actual, "nope");
    assert_eq!(list[3].stderr, "Exception in thread main");
    assert_eq!(list[6].expected, None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn without_a_time_limit_a_correct_slow_run_passes() {
    let dir = ok(unique_dir("run-nolimit"));
    write(&dir, "1.in", "1");
    write(&dir, "1.out", "ok");
    let fake = Fake::new(true, |_| RunOutput {
        elapsed_ms: 9000,
        ..output("ok")
    });
    let report = ok(run_folder(
        &folder(&dir, |f| f.time_limit_ms = None),
        &fake,
        &dir.join("b"),
    )
    .await);
    assert_eq!(results(report)[0].status, TestStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_compile_error_returns_the_compiler_output_and_runs_nothing() {
    let dir = ok(unique_dir("run-compile"));
    write(&dir, "1.in", "1");
    let fake = Fake::new(false, |stdin| output(stdin));

    let report = ok(run_folder(&folder(&dir, |_| {}), &fake, &dir.join("b")).await);

    assert_eq!(
        report,
        RunReport::CompileError {
            output: "Main.java:3: error: ';' expected".into()
        }
    );
    assert!(ok(fake.runs.lock()).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_hackerrank_folder_runs_its_solution_class() {
    let dir = ok(unique_dir("run-class"));
    write(&dir, "1.in", "1");
    write(&dir, "1.out", "1");
    let fake = Fake::new(true, |stdin| output(stdin));
    ok(run_folder(
        &folder(&dir, |f| f.source_file = "Solution.java".into()),
        &fake,
        &dir.join("b"),
    )
    .await);
    assert_eq!(ok(fake.runs.lock())[0].0, "Solution");
    assert_eq!(ok(fake.compiles.lock())[0].0, dir.join("Solution.java"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn interactive_and_file_input_folders_are_disabled_without_compiling() {
    let dir = ok(unique_dir("run-off"));
    write(&dir, "1.in", "1");
    let fake = Fake::new(true, |stdin| output(stdin));
    for (interactive, input_kind, word) in [(true, "stdin", "interactive"), (false, "file", "file")]
    {
        let report = ok(run_folder(
            &folder(&dir, |f| {
                f.interactive = interactive;
                f.input_kind = input_kind.into();
                f.runs_off_reason =
                    tracker_core::practice::runs_off_reason(interactive, input_kind, "stdout");
            }),
            &fake,
            &dir.join("b"),
        )
        .await);
        match report {
            RunReport::RunsDisabled { reason } => assert!(reason.contains(word), "{reason}"),
            other => panic!("expected runsDisabled, got {other:?}"),
        }
    }
    assert!(ok(fake.compiles.lock()).is_empty());
    assert!(ok(fake.runs.lock()).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_stale_build_dir_is_cleared_before_compiling() {
    let dir = ok(unique_dir("run-stale"));
    let build = dir.join("b");
    ok(std::fs::create_dir_all(&build));
    write(&build, "Old.class", "stale");
    let fake = Fake::new(true, |stdin| output(stdin));
    ok(run_folder(&folder(&dir, |_| {}), &fake, &build).await);
    assert!(!build.join("Old.class").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
