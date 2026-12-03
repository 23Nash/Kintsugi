//! The single sync slot and the status the frontend sees.
//!
//! One sync runs at a time. Its status goes out as the `sync://status` event
//! after every change, with a `seq` that only grows so the frontend can drop
//! stale events; `sync_status` returns the latest for the first render.

use std::sync::Mutex;

use serde::Serialize;

pub const STATUS_EVENT: &str = "sync://status";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub seq: u64,
    pub running: bool,
    /// Submissions fetched and newly stored in the current or last run.
    pub fetched: u32,
    pub inserted: u32,
    pub last_finished_at: Option<String>,
    /// Errors from the last run, one per failed account.
    pub errors: Vec<String>,
    /// Problems that did not fail the sync, such as a failed catalogue refresh.
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartSync {
    pub already_running: bool,
}

#[derive(Debug, Default)]
pub struct SyncSlot {
    status: Mutex<SyncStatus>,
}

impl SyncSlot {
    fn update(&self, change: impl FnOnce(&mut SyncStatus)) -> SyncStatus {
        let mut status = self.status.lock().unwrap_or_else(|e| e.into_inner());
        change(&mut status);
        status.seq += 1;
        status.clone()
    }

    pub fn current(&self) -> SyncStatus {
        self.status
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Claims the slot. `None` if a sync is already running.
    pub fn begin(&self) -> Option<SyncStatus> {
        let mut claimed = false;
        let status = self.update(|s| {
            if !s.running {
                claimed = true;
                s.running = true;
                s.fetched = 0;
                s.inserted = 0;
                s.errors.clear();
                s.warnings.clear();
            }
        });
        claimed.then_some(status)
    }

    /// Adds one page's counts, on top of what earlier accounts in this run fetched.
    pub fn progress(&self, base: (u32, u32), fetched: u32, inserted: u32) -> SyncStatus {
        self.update(|s| {
            s.fetched = base.0 + fetched;
            s.inserted = base.1 + inserted;
        })
    }

    pub fn fail_account(&self, message: String) -> SyncStatus {
        self.update(|s| s.errors.push(message))
    }

    pub fn warn(&self, message: String) -> SyncStatus {
        self.update(|s| s.warnings.push(message))
    }

    pub fn finish(&self, finished_at: String) -> SyncStatus {
        self.update(|s| {
            s.running = false;
            s.last_finished_at = Some(finished_at);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_sync_can_hold_the_slot() {
        let slot = SyncSlot::default();
        let first = slot.begin().unwrap();
        assert!(first.running);
        assert!(slot.begin().is_none());
        slot.finish("t".into());
        assert!(slot.begin().is_some());
    }

    #[test]
    fn seq_grows_with_every_change() {
        let slot = SyncSlot::default();
        let a = slot.begin().unwrap().seq;
        let b = slot.progress((0, 0), 10, 2).seq;
        let c = slot.fail_account("boom".into()).seq;
        let d = slot.finish("t".into()).seq;
        assert!(a < b && b < c && c < d);
    }

    #[test]
    fn progress_adds_to_earlier_accounts_and_a_new_run_resets() {
        let slot = SyncSlot::default();
        slot.begin();
        slot.progress((0, 0), 500, 500);
        let second = slot.progress((500, 500), 20, 3);
        assert_eq!((second.fetched, second.inserted), (520, 503));
        slot.fail_account("x".into());
        slot.warn("catalogue".into());
        let done = slot.finish("2026-11-30T00:00:00.000Z".into());
        assert!(!done.running);
        assert_eq!(done.errors, ["x"]);
        assert_eq!(done.warnings, ["catalogue"]);
        assert_eq!(
            done.last_finished_at.as_deref(),
            Some("2026-11-30T00:00:00.000Z")
        );

        let again = slot.begin().unwrap();
        assert_eq!((again.fetched, again.inserted), (0, 0));
        assert!(again.errors.is_empty());
        assert!(again.warnings.is_empty());
        assert_eq!(
            again.last_finished_at.as_deref(),
            Some("2026-11-30T00:00:00.000Z")
        );
    }

    #[test]
    fn serialises_in_camel_case() {
        let json = serde_json::to_value(SyncStatus::default()).unwrap();
        assert!(json.get("lastFinishedAt").is_some());
        let start = serde_json::to_value(StartSync {
            already_running: true,
        })
        .unwrap();
        assert_eq!(start["alreadyRunning"], true);
    }
}
