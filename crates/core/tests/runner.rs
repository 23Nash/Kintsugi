//! The Runner: the disabled check, the kept JDK, and the kept report. No JDK is run.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tracker_core::Error;
use tracker_core::practice::{Folder, Jdk, RunReport, Runner};

fn jdk() -> Jdk {
    Jdk {
        javac: PathBuf::from("jdk/bin/javac"),
        java: PathBuf::from("jdk/bin/java"),
        version: "25.0.1".into(),
    }
}

/// A runner whose search counts its calls and finds a JDK only when `present`.
fn runner(present: bool) -> (Runner, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let runner = Runner::with_locator(
        PathBuf::from("cache"),
        Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            present.then(jdk)
        }),
    );
    (runner, calls)
}

fn folder(runs_off_reason: Option<&str>) -> Folder {
    Folder {
        id: 7,
        judge: "codeforces".into(),
        external_id: "1950/C".into(),
        name: "Clock Conversion".into(),
        url: "https://codeforces.com/contest/1950/problem/C".into(),
        path: "sol".into(),
        source_file: "Main.java".into(),
        time_limit_ms: Some(1000),
        memory_limit_mb: Some(256),
        interactive: false,
        input_kind: "stdin".into(),
        output_kind: "stdout".into(),
        runs_off_reason: runs_off_reason.map(str::to_owned),
        created_at: "2026-12-02T10:00:00.000Z".into(),
    }
}

#[tokio::test]
async fn the_jdk_is_found_once_and_kept() {
    let (runner, calls) = runner(true);

    runner.toolchain().await.unwrap();
    runner.toolchain().await.unwrap();

    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_missing_jdk_is_searched_for_again_on_the_next_run() {
    let (runner, calls) = runner(false);

    for expected in 1..=2 {
        assert!(matches!(
            runner.toolchain().await,
            Err(Error::ToolMissing(_))
        ));
        assert_eq!(calls.load(Ordering::SeqCst), expected);
    }
}

#[tokio::test]
async fn a_folder_with_runs_off_reports_that_without_a_jdk_and_keeps_the_report() {
    let (runner, calls) = runner(false);
    let folder = folder(Some("this problem is interactive"));

    let report = runner.run(&folder).await.unwrap();

    assert_eq!(
        report,
        RunReport::RunsDisabled {
            reason: "this problem is interactive".into()
        }
    );
    assert_eq!(runner.reports().get(7), Some(report));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_run_with_no_jdk_is_tool_missing_and_keeps_no_report() {
    let (runner, _) = runner(false);

    let result = runner.run(&folder(None)).await;

    assert!(matches!(result, Err(Error::ToolMissing(_))));
    assert_eq!(runner.reports().get(7), None);
}
