//! One Local run end to end: the disabled check, finding the JDK, the build
//! dir, the run, and keeping the report. The shell only emits the event.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::folder::Folder;
use super::run::{Reports, RunReport, build_dir, run_folder};
use super::toolchain::{Jdk, JdkToolchain, jdk_missing, locate_jdk};
use crate::{Error, Result};

type Locator = Arc<dyn Fn() -> Option<Jdk> + Send + Sync>;

/// Runs folders' tests. The JDK is found once and kept; a run that finds none
/// looks again next time, and a `toolMissing` from a run drops the kept one.
pub struct Runner {
    cache_dir: PathBuf,
    reports: Reports,
    locate: Locator,
    jdk: Mutex<Option<JdkToolchain>>,
}

impl Runner {
    /// Build dirs live under `cache_dir`.
    pub fn new(cache_dir: PathBuf) -> Self {
        Self::with_locator(cache_dir, Arc::new(locate_jdk))
    }

    /// `locate` blocks (it runs `javac -version`); it is called off the async runtime.
    pub fn with_locator(cache_dir: PathBuf, locate: Locator) -> Self {
        Self {
            cache_dir,
            reports: Reports::default(),
            locate,
            jdk: Mutex::new(None),
        }
    }

    /// The latest report per folder, in memory only.
    pub fn reports(&self) -> &Reports {
        &self.reports
    }

    fn kept(&self) -> Option<JdkToolchain> {
        self.jdk.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn keep(&self, toolchain: Option<JdkToolchain>) {
        *self.jdk.lock().unwrap_or_else(|e| e.into_inner()) = toolchain;
    }

    /// The kept toolchain, else a fresh search. `ToolMissing` when there is no
    /// JDK 21 or newer.
    pub async fn toolchain(&self) -> Result<JdkToolchain> {
        if let Some(toolchain) = self.kept() {
            return Ok(toolchain);
        }
        let locate = Arc::clone(&self.locate);
        let found = tokio::task::spawn_blocking(move || locate())
            .await
            .map_err(|e| Error::Io(std::io::Error::other(e.to_string())))?;
        let toolchain = found.map(JdkToolchain::new).ok_or_else(jdk_missing)?;
        self.keep(Some(toolchain.clone()));
        Ok(toolchain)
    }

    /// Compiles the folder and runs every Sample test, and keeps the report.
    /// Never writes to the database.
    pub async fn run(&self, folder: &Folder) -> Result<RunReport> {
        let report = match RunReport::disabled_for(folder) {
            Some(disabled) => disabled,
            None => {
                let toolchain = self.toolchain().await?;
                let build = build_dir(&self.cache_dir, folder.id);
                let ran = run_folder(folder, &toolchain, &build).await;
                if matches!(ran, Err(Error::ToolMissing(_))) {
                    self.keep(None);
                }
                ran?
            }
        };
        self.reports.set(folder.id, report.clone());
        Ok(report)
    }
}
