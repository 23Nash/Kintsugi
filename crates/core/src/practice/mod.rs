//! Practice flow: Solution folders made from Competitive Companion problems.
//!
//! No Tauri here. The shell passes the default folder root and a callback.

mod companion;
mod folder;
mod listener;
mod page;
mod template;
mod zed;

pub use companion::{ProblemRef, Sample, Task, map_url};
pub use folder::{
    Folder, folder_by_id, folder_for_problem, list_folders, receive, runs_off_reason,
};
pub use listener::{Listener, ListenerStatus, OnReceived, Received};
pub use page::problem_page_url;
pub use zed::{ZedCommand, find_zed, locate_zed, open as open_in_zed, zed_candidates, zed_command};
