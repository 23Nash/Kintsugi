//! The Competitive Companion listener on a real socket, with the extension's JSON.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tracker_core::practice::{Folder, Listener, ListenerStatus, Received, list_folders};
use tracker_core::settings::set_solutions_root;
use tracker_core::sync::http::ReqwestFetcher;
use tracker_core::{Pool, open_in_memory};

#[path = "../src/test_dir.rs"]
mod test_dir;

use test_dir::unique_dir;

/// Unwraps in helpers, which clippy's test allowance does not cover.
fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{error:?}"),
    }
}

struct Harness {
    pool: Pool,
    listener: Listener,
    events: UnboundedReceiver<Received>,
    root: PathBuf,
    port: u16,
    client: reqwest::Client,
}

async fn harness() -> Harness {
    // Installs the TLS provider reqwest needs, as the app does at startup.
    let _ = ok(ReqwestFetcher::new());
    let pool = ok(open_in_memory().await);
    let root = ok(unique_dir("practice"));
    let (sender, events) = unbounded_channel();
    let listener = Listener::new(
        pool.clone(),
        root.clone(),
        Arc::new(move |received| {
            let _ = sender.send(received);
        }),
    );
    listener.start(0).await;
    let ListenerStatus::Listening { port } = listener.status() else {
        panic!("not listening: {:?}", listener.status());
    };
    Harness {
        pool,
        listener,
        events,
        root,
        port,
        client: reqwest::Client::new(),
    }
}

impl Harness {
    async fn post(&self, body: String) -> reqwest::StatusCode {
        let sent = self
            .client
            .post(format!("http://127.0.0.1:{}/", self.port))
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await;
        ok(sent).status()
    }

    async fn next_event(&mut self) -> Received {
        let waited = tokio::time::timeout(Duration::from_secs(5), self.events.recv()).await;
        match ok(waited) {
            Some(event) => event,
            None => panic!("channel closed"),
        }
    }

    async fn next_folder(&mut self) -> Folder {
        match self.next_event().await {
            Received::Folder { folder, .. } => *folder,
            other => panic!("expected a folder, got {other:?}"),
        }
    }

    fn cleanup(&self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Codeforces 954G as the extension sends it.
fn payload(url: &str, extra: &str) -> String {
    format!(
        r#"{{
  "name": "G. Castle Defense",
  "group": "Codeforces - Educational Codeforces Round 40 (Rated for Div. 2)",
  "url": "{url}",
  "interactive": false,
  "memoryLimit": 256,
  "timeLimit": 1500,
  "tests": [
    {{"input": "5 0 6\n5 4 3 4 9\n", "output": "5\n"}},
    {{"input": "4 2 0\n4 5 6 7\n", "output": "6\n"}}
  ],
  "testType": "single",
  "input": {{"type": "stdin"}},
  "output": {{"type": "stdout"}},
  "languages": {{"java": {{"mainClass": "Main", "taskClass": "GCastleDefense"}}}},
  "batch": {{"id": "123e67c8-03c6-44a4-a3f9-5918533f9fb2", "size": 1}}{extra}
}}"#
    )
}

const URL_954G: &str = "https://codeforces.com/problemset/problem/954/G";

fn read(path: &Path) -> String {
    ok(std::fs::read_to_string(path))
}

#[tokio::test]
async fn a_codeforces_problem_gets_a_folder_with_template_and_samples() {
    let mut h = harness().await;
    assert_eq!(h.post(payload(URL_954G, "")).await, 200);
    let Received::Folder {
        folder,
        open_editor,
    } = h.next_event().await
    else {
        panic!("expected a folder");
    };
    let folder = *folder;
    assert!(open_editor, "a single problem opens the editor");

    let dir = h.root.join("codeforces").join("954G");
    assert_eq!(Path::new(&folder.path), dir);
    let source = read(&dir.join("Main.java"));
    assert!(source.contains("public class Main"));
    assert!(source.contains("BufferedReader"));
    assert!(source.contains("StringTokenizer"));
    assert!(source.contains("PrintWriter"));
    assert_eq!(read(&dir.join("1.in")), "5 0 6\n5 4 3 4 9\n");
    assert_eq!(read(&dir.join("1.out")), "5\n");
    assert_eq!(read(&dir.join("2.in")), "4 2 0\n4 5 6 7\n");
    assert_eq!(read(&dir.join("2.out")), "6\n");

    let stored = list_folders(&h.pool).await.unwrap();
    assert_eq!(stored, vec![folder.clone()]);
    assert_eq!(folder.judge, "codeforces");
    assert_eq!(folder.external_id, "954/G");
    assert_eq!(folder.name, "G. Castle Defense");
    assert_eq!(folder.url, URL_954G);
    assert_eq!(folder.source_file, "Main.java");
    assert_eq!(folder.time_limit_ms, Some(1500));
    assert_eq!(folder.memory_limit_mb, Some(256));
    assert_eq!(folder.runs_off_reason, None);
    h.cleanup();
}

#[tokio::test]
async fn a_hackerrank_problem_gets_a_solution_folder_and_no_problems_row() {
    let mut h = harness().await;
    let url = "https://www.hackerrank.com/challenges/solve-me-first/problem";
    assert_eq!(h.post(payload(url, "")).await, 200);
    let folder = h.next_folder().await;

    let dir = h.root.join("hackerrank").join("solve-me-first");
    assert_eq!(Path::new(&folder.path), dir);
    let source = read(&dir.join("Solution.java"));
    assert!(source.contains("public class Solution"));
    assert!(source.contains("BufferedReader"));
    assert!(source.contains("StringTokenizer"));
    assert!(source.contains("PrintWriter"));
    assert!(!dir.join("Main.java").exists());
    assert_eq!(read(&dir.join("1.in")), "5 0 6\n5 4 3 4 9\n");
    assert_eq!(folder.judge, "hackerrank");
    assert_eq!(folder.external_id, "solve-me-first");
    assert_eq!(folder.source_file, "Solution.java");
    assert_eq!(folder.runs_off_reason, None);
    assert_eq!(list_folders(&h.pool).await.unwrap(), vec![folder]);

    let problems: i64 = ok(sqlx::query_scalar("SELECT COUNT(*) FROM problems")
        .fetch_one(&h.pool)
        .await);
    assert_eq!(problems, 0, "practice only: no review state");

    let contest = "https://www.hackerrank.com/contests/week-1/challenges/solve-me-first";
    assert_eq!(h.post(payload(contest, "")).await, 200);
    assert_eq!(h.next_folder().await.external_id, "solve-me-first");
    assert_eq!(ok(list_folders(&h.pool).await).len(), 1, "same folder");

    let page =
        ok(tracker_core::practice::problem_page_url(&h.pool, "hackerrank", "solve-me-first").await);
    assert_eq!(page, url);
    h.cleanup();
}

#[tokio::test]
async fn the_other_codeforces_url_shapes_map_to_the_same_folder_name() {
    let mut h = harness().await;
    for url in [
        "https://codeforces.com/contest/954/problem/G",
        "https://codeforces.com/gym/104000/problem/B",
    ] {
        assert_eq!(h.post(payload(url, "")).await, 200);
        h.next_folder().await;
    }
    assert!(h.root.join("codeforces/954G/Main.java").is_file());
    assert!(h.root.join("codeforces/104000B/Main.java").is_file());
    h.cleanup();
}

#[tokio::test]
async fn a_second_post_writes_only_missing_files_and_deletes_nothing() {
    let mut h = harness().await;
    h.post(payload(URL_954G, "")).await;
    h.next_folder().await;
    let dir = h.root.join("codeforces").join("954G");

    std::fs::write(dir.join("Main.java"), "my work").unwrap();
    std::fs::write(dir.join("3.in"), "mine").unwrap();
    std::fs::remove_file(dir.join("1.out")).unwrap();

    h.post(payload(URL_954G, "")).await;
    h.next_folder().await;

    assert_eq!(read(&dir.join("Main.java")), "my work");
    assert_eq!(read(&dir.join("3.in")), "mine");
    assert_eq!(read(&dir.join("1.out")), "5\n");
    assert_eq!(list_folders(&h.pool).await.unwrap().len(), 1);
    h.cleanup();
}

#[tokio::test]
async fn a_deleted_folder_is_created_again_at_its_stored_path() {
    let mut h = harness().await;
    h.post(payload(URL_954G, "")).await;
    let first = h.next_folder().await;
    std::fs::remove_dir_all(&first.path).unwrap();

    // The owner moves the root afterwards; the stored path still wins.
    let elsewhere = unique_dir("elsewhere").unwrap();
    set_solutions_root(&h.pool, elsewhere.to_str())
        .await
        .unwrap();

    h.post(payload(URL_954G, "")).await;
    let again = h.next_folder().await;
    assert_eq!(again.path, first.path);
    assert!(Path::new(&first.path).join("Main.java").is_file());
    assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(&elsewhere);
    h.cleanup();
}

#[tokio::test]
async fn a_chosen_solutions_root_is_used_for_new_folders() {
    let mut h = harness().await;
    let chosen = unique_dir("chosen").unwrap();
    set_solutions_root(&h.pool, chosen.to_str()).await.unwrap();
    h.post(payload(URL_954G, "")).await;
    h.next_folder().await;
    assert!(chosen.join("codeforces/954G/Main.java").is_file());
    assert!(!h.root.join("codeforces").exists());
    let _ = std::fs::remove_dir_all(&chosen);
    h.cleanup();
}

#[tokio::test]
async fn an_unsupported_page_makes_no_folder_and_names_the_url() {
    let mut h = harness().await;
    let url = "https://atcoder.jp/contests/abc300/tasks/abc300_a";
    assert_eq!(h.post(payload(url, "")).await, 200);
    match h.next_event().await {
        Received::Rejected(message) => assert!(message.contains(url), "{message}"),
        other => panic!("expected a rejection, got {other:?}"),
    }
    assert!(list_folders(&h.pool).await.unwrap().is_empty());
    assert_eq!(std::fs::read_dir(&h.root).unwrap().count(), 0);
    h.cleanup();
}

#[tokio::test]
async fn invalid_json_gets_400_and_is_reported() {
    let mut h = harness().await;
    assert_eq!(h.post("{not json".into()).await, 400);
    assert!(matches!(h.next_event().await, Received::Invalid(_)));
    assert!(list_folders(&h.pool).await.unwrap().is_empty());
    h.cleanup();
}

#[tokio::test]
async fn every_problem_of_a_batch_gets_a_folder() {
    let mut h = harness().await;
    let batch = "";
    for url in [
        "https://codeforces.com/contest/1950/problem/A",
        "https://codeforces.com/contest/1950/problem/B",
    ] {
        assert_eq!(
            h.post(payload(url, batch).replace(r#""size": 1"#, r#""size": 2"#))
                .await,
            200
        );
        let Received::Folder { open_editor, .. } = h.next_event().await else {
            panic!("expected a folder");
        };
        assert!(!open_editor, "a batch must not open the editor");
    }
    assert!(h.root.join("codeforces/1950A/Main.java").is_file());
    assert!(h.root.join("codeforces/1950B/Main.java").is_file());
    assert_eq!(list_folders(&h.pool).await.unwrap().len(), 2);
    h.cleanup();
}

#[tokio::test]
async fn interactive_and_file_input_problems_get_a_folder_that_says_why_runs_are_off() {
    let mut h = harness().await;
    let interactive =
        payload(URL_954G, "").replace(r#""interactive": false"#, r#""interactive": true"#);
    h.post(interactive).await;
    let folder = h.next_folder().await;
    assert!(folder.interactive);
    assert!(folder.runs_off_reason.unwrap().contains("interactive"));
    assert!(Path::new(&folder.path).join("Main.java").is_file());

    let file_input = payload("https://codeforces.com/contest/1/problem/A", "").replace(
        r#""input": {"type": "stdin"}"#,
        r#""input": {"type": "file", "fileName": "input.txt"}"#,
    );
    h.post(file_input).await;
    let folder = h.next_folder().await;
    assert_eq!(folder.input_kind, "file");
    assert!(folder.runs_off_reason.unwrap().contains("input"));
    assert!(Path::new(&folder.path).join("1.in").is_file());
    h.cleanup();
}

#[tokio::test]
async fn a_busy_port_is_reported_and_a_restart_on_a_free_port_recovers() {
    let h = harness().await;
    let busy = h.port;
    let other = Listener::new(h.pool.clone(), h.root.clone(), Arc::new(|_| {}));
    other.start(busy).await;
    assert_eq!(other.status(), ListenerStatus::PortInUse { port: busy });

    other.start(0).await;
    assert!(matches!(other.status(), ListenerStatus::Listening { .. }));
    other.stop().await;
    assert_eq!(other.status(), ListenerStatus::Stopped);

    h.listener.stop().await;
    assert_eq!(h.listener.status(), ListenerStatus::Stopped);
    h.cleanup();
}
