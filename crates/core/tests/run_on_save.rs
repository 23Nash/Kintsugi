//! Run on save: saving the source file in a watched folder runs the tests once.
//! A fake toolchain stands in for the JDK.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tracker_core::Result as CoreResult;
use tracker_core::practice::{
    CompileOutcome, Folder, RunFn, RunOutput, Toolchain, Watcher, run_folder,
};

#[path = "../src/test_dir.rs"]
mod test_dir;

use test_dir::unique_dir;

fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{error:?}"),
    }
}

/// Counts compiles; each run compiles once.
struct Counting(Arc<AtomicUsize>);

impl Toolchain for Counting {
    async fn compile(&self, _source: &Path, _build_dir: &Path) -> CoreResult<CompileOutcome> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(CompileOutcome {
            success: true,
            output: String::new(),
        })
    }

    async fn run(
        &self,
        _build_dir: &Path,
        _class: &str,
        stdin: &str,
        _wall_limit: Duration,
    ) -> CoreResult<RunOutput> {
        Ok(RunOutput {
            stdout: stdin.to_owned(),
            stderr: String::new(),
            exit_code: Some(0),
            killed: false,
            elapsed_ms: 1,
        })
    }
}

fn folder(dir: &Path) -> Folder {
    Folder {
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
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn saving_the_source_file_runs_the_tests_once() {
    let dir = ok(unique_dir("run-on-save"));
    let build = ok(unique_dir("run-on-save-build"));
    ok(std::fs::write(dir.join("1.in"), "a"));
    ok(std::fs::write(dir.join("1.out"), "a"));
    ok(std::fs::write(dir.join("Main.java"), "class Main {}"));
    let compiles = Arc::new(AtomicUsize::new(0));

    let run: RunFn = {
        let compiles = Arc::clone(&compiles);
        let build = build.clone();
        Arc::new(move |folder: Folder| {
            let toolchain = Counting(Arc::clone(&compiles));
            let build = build.clone();
            Box::pin(async move {
                let _ = run_folder(&folder, &toolchain, &build).await;
            })
        })
    };
    let watcher = ok(Watcher::new(run));
    ok(watcher.watch(&folder(&dir)));
    // Watching twice changes nothing.
    ok(watcher.watch(&folder(&dir)));

    // Other files in the folder are not saves of the source.
    ok(std::fs::write(dir.join("notes.txt"), "x"));
    // Several quick writes are one save.
    ok(std::fs::write(dir.join("Main.java"), "class Main { }"));
    ok(std::fs::write(dir.join("Main.java"), "class Main {  }"));

    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while compiles.load(Ordering::SeqCst) == 0 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "no run within 5 s of the save"
        );
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    // Long enough for a stray second run to show up.
    tokio::time::sleep(Duration::from_millis(1000)).await;
    assert_eq!(compiles.load(Ordering::SeqCst), 1);

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&build);
}
