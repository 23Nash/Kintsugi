//! Run on save: watch each Solution folder's source file and run its tests
//! when it is saved. The set of watched folders lives in memory only.

use std::collections::HashMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use notify_debouncer_mini::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{
    DebounceEventResult, DebouncedEvent, DebouncedEventBatch, DebouncedEventKind, Debouncer,
    new_debouncer,
};

use super::folder::Folder;
use crate::{Error, Result};

/// Saves closer together than this count as one.
pub const DEBOUNCE: Duration = Duration::from_millis(300);

/// What a save does to one folder's runs: at most one run is going and at most
/// one more is waiting, however many saves arrive meanwhile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunQueue {
    #[default]
    Idle,
    Running,
    /// A run is going and a save arrived during it.
    Queued,
}

impl RunQueue {
    /// A save arrived. `true` means start a run now.
    pub fn save(&mut self) -> bool {
        match self {
            Self::Idle => {
                *self = Self::Running;
                true
            }
            Self::Running | Self::Queued => {
                *self = Self::Queued;
                false
            }
        }
    }

    /// The run ended. `true` means run once more.
    pub fn finished(&mut self) -> bool {
        match self {
            Self::Queued => {
                *self = Self::Running;
                true
            }
            Self::Idle | Self::Running => {
                *self = Self::Idle;
                false
            }
        }
    }
}

/// Runs one folder's tests. Supplied by the shell.
pub type RunFn = Arc<dyn Fn(Folder) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

struct Watched {
    folder: Folder,
    queue: RunQueue,
}

type Watching = Arc<Mutex<HashMap<PathBuf, Watched>>>;

fn lock(watching: &Watching) -> MutexGuard<'_, HashMap<PathBuf, Watched>> {
    watching.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Watches Solution folders and calls the run function on each save.
pub struct Watcher {
    watching: Watching,
    debouncer: Mutex<Debouncer<RecommendedWatcher>>,
}

impl Watcher {
    /// Must be called inside a tokio runtime: runs are spawned onto it.
    pub fn new(run: RunFn) -> Result<Self> {
        let watching: Watching = Arc::default();
        let handle = tokio::runtime::Handle::current();
        let shared = Arc::clone(&watching);
        let debouncer = new_debouncer(DEBOUNCE, move |result: DebounceEventResult| {
            // A watcher error or a rescan request carries no save to act on.
            let Ok(DebouncedEventBatch::Events(events)) = result else {
                return;
            };
            for event in events.into_iter().filter(is_save) {
                let start = lock(&shared)
                    .get_mut(&event.path)
                    .is_some_and(|watched| watched.queue.save());
                if start {
                    handle.spawn(drive(Arc::clone(&shared), event.path, Arc::clone(&run)));
                }
            }
        })
        .map_err(to_error)?;
        Ok(Self {
            watching,
            debouncer: Mutex::new(debouncer),
        })
    }

    /// Starts watching `folder`'s source file. Watching a folder twice is a no-op.
    pub fn watch(&self, folder: &Folder) -> Result<()> {
        let dir = PathBuf::from(&folder.path);
        let source = dir.join(&folder.source_file);
        if lock(&self.watching).contains_key(&source) {
            return Ok(());
        }
        self.debouncer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .watcher()
            .watch(&dir, RecursiveMode::NonRecursive)
            .map_err(to_error)?;
        lock(&self.watching).insert(
            source,
            Watched {
                folder: folder.clone(),
                queue: RunQueue::Idle,
            },
        );
        Ok(())
    }
}

/// A save is a path that went quiet for [`DEBOUNCE`]. The debouncer also sends
/// `AnyContinuous` while writes keep arriving, always followed by `Any`;
/// counting both would run the tests twice for one save.
fn is_save(event: &DebouncedEvent) -> bool {
    event.kind == DebouncedEventKind::Any
}

fn to_error(error: notify_debouncer_mini::notify::Error) -> Error {
    Error::Io(std::io::Error::other(error.to_string()))
}

/// Runs the folder, and once more for a save that arrived during the run.
async fn drive(watching: Watching, source: PathBuf, run: RunFn) {
    loop {
        let Some(folder) = lock(&watching).get(&source).map(|w| w.folder.clone()) else {
            return;
        };
        // Its own task, so a panic in the run is caught here instead of ending
        // this one with the queue still `Running`.
        let task = Arc::clone(&run);
        let ran = tokio::spawn(async move { task(folder).await }).await;
        let mut map = lock(&watching);
        let Some(watched) = map.get_mut(&source) else {
            return;
        };
        if ran.is_err() {
            watched.queue = RunQueue::Idle;
            return;
        }
        if !watched.queue.finished() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_settled_event_is_a_save() {
        let path = PathBuf::from("Main.java");
        assert!(is_save(&DebouncedEvent::new(
            path.clone(),
            DebouncedEventKind::Any
        )));
        // Sent while writes keep coming; the `Any` after it is the save.
        assert!(!is_save(&DebouncedEvent::new(
            path,
            DebouncedEventKind::AnyContinuous
        )));
    }

    fn folder() -> Folder {
        Folder {
            id: 1,
            judge: "codeforces".into(),
            external_id: "1/A".into(),
            name: "n".into(),
            url: "u".into(),
            path: "p".into(),
            source_file: "Main.java".into(),
            time_limit_ms: None,
            memory_limit_mb: None,
            interactive: false,
            input_kind: "stdin".into(),
            output_kind: "stdout".into(),
            runs_off_reason: None,
            created_at: "t".into(),
        }
    }

    #[tokio::test]
    async fn a_panicking_run_returns_the_queue_to_idle() {
        let source = PathBuf::from("p").join("Main.java");
        let watching: Watching = Arc::default();
        lock(&watching).insert(
            source.clone(),
            Watched {
                folder: folder(),
                queue: RunQueue::Running,
            },
        );
        let run: RunFn = Arc::new(|_| Box::pin(async { panic!("run failed") }));

        drive(Arc::clone(&watching), source.clone(), run).await;

        assert_eq!(lock(&watching)[&source].queue, RunQueue::Idle);
        assert!(lock(&watching).get_mut(&source).unwrap().queue.save());
    }

    #[test]
    fn a_save_while_idle_starts_a_run() {
        let mut queue = RunQueue::Idle;
        assert!(queue.save());
        assert_eq!(queue, RunQueue::Running);
        assert!(!queue.finished());
        assert_eq!(queue, RunQueue::Idle);
    }

    #[test]
    fn saves_during_a_run_queue_exactly_one_more_run() {
        let mut queue = RunQueue::Idle;
        assert!(queue.save());
        assert!(!queue.save());
        assert!(!queue.save());
        assert!(!queue.save());
        // The queued run starts when the first ends, and nothing follows it.
        assert!(queue.finished());
        assert_eq!(queue, RunQueue::Running);
        assert!(!queue.finished());
        assert_eq!(queue, RunQueue::Idle);
    }

    #[test]
    fn a_save_during_the_queued_run_queues_again() {
        let mut queue = RunQueue::Idle;
        assert!(queue.save());
        assert!(!queue.save());
        assert!(queue.finished());
        assert!(!queue.save());
        assert!(queue.finished());
        assert!(!queue.finished());
    }
}
