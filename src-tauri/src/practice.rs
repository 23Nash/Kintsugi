//! Practice state: the Companion listener and the events it feeds.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tracker_core::Pool;
use tracker_core::practice::{
    JdkStatus, Listener, ListenerStatus, Received, Reports, locate_zed, open_in_zed,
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
    cache_dir: PathBuf,
    reports: Reports,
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

/// Settings and the Practice screen say whether Zed is installed.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ZedStatus {
    pub found: bool,
    pub path: Option<String>,
}

impl ZedStatus {
    pub fn locate() -> Self {
        let path = locate_zed().map(|p| p.to_string_lossy().into_owned());
        Self {
            found: path.is_some(),
            path,
        }
    }
}

impl PracticeState {
    pub fn unavailable(default_root: PathBuf, cache_dir: PathBuf) -> Self {
        Self {
            listener: None,
            default_root,
            cache_dir,
            reports: Reports::default(),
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
        let listener = Arc::new(Listener::new(
            pool,
            default_root.clone(),
            Arc::new(move |received| forward(&app, received)),
        ));
        listener.start(port).await;
        log::info!("Companion listener: {:?}", listener.status());
        Self {
            listener: Some(listener),
            default_root,
            cache_dir,
            reports: Reports::default(),
        }
    }

    pub fn default_root(&self) -> &PathBuf {
        &self.default_root
    }

    /// The app cache dir; build dirs for Local runs live under it.
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// The latest Local run reports, in memory only.
    pub fn reports(&self) -> &Reports {
        &self.reports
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

/// Turns what the listener received into logs and events.
fn forward(app: &AppHandle, received: Received) {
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
