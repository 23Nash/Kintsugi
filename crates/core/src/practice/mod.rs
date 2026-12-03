//! Practice flow: Solution folders made from Competitive Companion problems.
//!
//! No Tauri here. The shell passes the default folder root and a callback.

mod companion;
mod folder;
mod listener;
mod page;
mod run;
mod runner;
mod template;
mod toolchain;
mod watch;
mod zed;

pub use companion::{ProblemRef, Sample, Task, map_url};
pub use folder::{
    Folder, folder_by_id, folder_for_problem, list_folders, receive, runs_off_reason,
};
pub use listener::{Listener, ListenerStatus, OnReceived, Received};
pub use page::problem_page_url;
pub use run::{
    FolderReport, Reports, RunReport, TestResult, TestStatus, WALL_LIMIT, build_dir, run_folder,
    tokens_equal,
};
pub use runner::Runner;
pub use toolchain::{
    CommandLine, CompileOutcome, JAVA_RELEASE, Jdk, JdkCandidate, JdkStatus, JdkToolchain,
    RunOutput, Toolchain, compile_command, find_jdk, jdk_candidates, locate_jdk,
    parse_javac_version, run_command,
};
pub use watch::{DEBOUNCE, RunFn, RunQueue, Watcher};
pub use zed::{
    ZedCommand, ZedStatus, find_zed, locate_zed, open as open_in_zed, zed_candidates, zed_command,
};
