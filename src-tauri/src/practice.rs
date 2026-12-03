//! Practice state: the Companion listener and the events it feeds.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tracker_core::Pool;
use tracker_core::practice::{
    Folder, FolderReport, JdkStatus, Listener, ListenerStatus, Received, RunFn, RunReport, Runner,
    Watcher, ZedStatus, open_in_zed,
};

/// A Solution folder was created or reused. Payload: the folder.
pub const RECEIVED_EVENT: &str = "practice://received";
/// A problem could not become a folder. Payload: a message for the owner.
pub const REJECTED_EVENT: &str = "practice://rejected";

/// A new report for a folder. Payload: `{ folderId, report }`.
pub const RUN_EVENT: &str = "practice://run";

const DEFAULT_ROOT_DIR: &str = "Kintsugi Solutions";

/// Where folders go when the owner has not chosen a root.
pub fn default_root(documents: Option<PathBuf>, fallback: PathBuf) -> PathBuf {
    documents.unwrap_or(fallback).join(DEFAULT_ROOT_DIR)
}

/// Managed state. `listener` is `None` when the database did not open.
pub struct PracticeState {
    listener: Option<Arc<Listener>>,
    default_root: PathBuf,
    runner: Arc<Runner>,
    /// Watches the folders received or opened since launch for saves.
    watcher: Option<Arc<Watcher>>,
}

/// What the Practice screen and Settings show about the listener.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeStatus {
    pub listener: ListenerStatus,
    /// The folder root in force: the chosen one, else the default.
    pub solutions_root: String,
    /// Whether Zed was found, and where.
    pub zed: ZedStatus,
    /// Whether a JDK 21 or newer was found, and its version.
    pub jdk: JdkStatus,
}

impl PracticeState {
    pub fn unavailable(default_root: PathBuf, cache_dir: PathBuf) -> Self {
        Self {
            listener: None,
            default_root,
            runner: Arc::new(Runner::new(cache_dir)),
            watcher: None,
        }
    }

    /// Builds the listener and starts it on `port`. A busy port is not fatal.
    pub async fn start(
        app: AppHandle,
        pool: Pool,
        default_root: PathBuf,
        cache_dir: PathBuf,
        port: u16,
    ) -> Self {
        let runner = Arc::new(Runner::new(cache_dir));
        let watcher = build_watcher(&app, &runner);
        let on_received = {
            let watcher = watcher.clone();
            Arc::new(move |received| forward(&app, watcher.as_deref(), received))
        };
        let listener = Arc::new(Listener::new(pool, default_root.clone(), on_received));
        listener.start(port).await;
        log::info!("Companion listener: {:?}", listener.status());
        Self {
            listener: Some(listener),
            default_root,
            runner,
            watcher,
        }
    }

    /// Watches a folder for saves of its source file.
    pub fn watch(&self, folder: &Folder) {
        if let Some(watcher) = &self.watcher {
            watch_logged(watcher, folder);
        }
    }

    pub fn default_root(&self) -> &PathBuf {
        &self.default_root
    }

    /// Runs folders' tests and keeps the latest reports.
    pub fn runner(&self) -> &Runner {
        &self.runner
    }

    pub fn listener_status(&self) -> ListenerStatus {
        self.listener
            .as_ref()
            .map_or(ListenerStatus::Stopped, |l| l.status())
    }

    /// Restarts the listener on a new port.
    pub async fn restart(&self, port: u16) {
        if let Some(listener) = &self.listener {
            listener.start(port).await;
            log::info!("Companion listener: {:?}", listener.status());
        }
    }
}

fn watch_logged(watcher: &Watcher, folder: &Folder) {
    if let Err(error) = watcher.watch(folder) {
        log::warn!("cannot watch {}: {error}", folder.path);
    }
}

/// Runs the folder through core, then emits `practice://run`.
pub async fn run_and_emit(
    app: &AppHandle,
    runner: &Runner,
    folder: &Folder,
) -> tracker_core::Result<RunReport> {
    let report = runner.run(folder).await?;
    let _ = app.emit(
        RUN_EVENT,
        FolderReport {
            folder_id: folder.id,
            report: report.clone(),
        },
    );
    Ok(report)
}

/// The watcher whose saves run a folder's tests. `None` if it cannot start.
fn build_watcher(app: &AppHandle, runner: &Arc<Runner>) -> Option<Arc<Watcher>> {
    let run: RunFn = {
        let app = app.clone();
        let runner = Arc::clone(runner);
        Arc::new(move |folder: Folder| {
            let app = app.clone();
            let runner = Arc::clone(&runner);
            Box::pin(async move {
                if let Err(error) = run_and_emit(&app, &runner, &folder).await {
                    log::warn!("run on save failed for {}: {error}", folder.path);
                }
            })
        })
    };
    match Watcher::new(run) {
        Ok(watcher) => Some(Arc::new(watcher)),
        Err(error) => {
            log::error!("cannot start the file watcher: {error}");
            None
        }
    }
}

/// Turns what the listener received into logs and events.
fn forward(app: &AppHandle, watcher: Option<&Watcher>, received: Received) {
    match received {
        Received::Folder {
            folder,
            open_editor,
        } => {
            log::info!("Solution folder ready: {}", folder.path);
            if open_editor
                && let Err(error) = open_in_zed(Path::new(&folder.path), &folder.source_file)
            {
                log::warn!("cannot open Zed: {error}");
                let _ = app.emit(REJECTED_EVENT, error.to_string());
            }
            if let Some(watcher) = watcher {
                watch_logged(watcher, &folder);
            }
            let _ = app.emit(RECEIVED_EVENT, folder);
        }
        Received::Rejected(message) => {
            log::warn!("{message}");
            let _ = app.emit(REJECTED_EVENT, message);
        }
        Received::Failed(message) => {
            log::error!("{message}");
            let _ = app.emit(REJECTED_EVENT, message);
        }
        Received::Invalid(message) => log::warn!("{message}"),
    }
}

#[cfg(test)]
mod tests {
    use super::default_root;
    use std::path::PathBuf;

    #[test]
    fn the_default_root_sits_in_documents_else_the_fallback() {
        let docs = PathBuf::from("docs");
        assert_eq!(
            default_root(Some(docs.clone()), PathBuf::from("data")),
            docs.join("Kintsugi Solutions")
        );
        assert_eq!(
            default_root(None, PathBuf::from("data")),
            PathBuf::from("data").join("Kintsugi Solutions")
        );
    }
}
