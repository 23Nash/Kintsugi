//! Practice flow: Solution folders made from Competitive Companion problems.
//!
//! No Tauri here. The shell passes the default folder root and a callback.

mod companion;
mod folder;
mod listener;
mod template;

pub use companion::{ProblemRef, Sample, Task, map_url};
pub use folder::{Folder, list_folders, receive, runs_off_reason};
pub use listener::{Listener, ListenerStatus, OnReceived, Received};
