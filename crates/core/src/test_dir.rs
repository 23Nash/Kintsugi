//! Temp directories for tests. `tests/*.rs` include this file by path, so unit
//! and integration tests share one helper without it being in the public API.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Creates a new, empty directory. Fails if the directory already exists.
pub(crate) fn unique_dir(name: &str) -> std::io::Result<PathBuf> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(dir_name(name, nanos));
    std::fs::create_dir(&dir)?;
    Ok(dir)
}

fn dir_name(name: &str, nanos: u128) -> String {
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!(
        "kintsugi-test-{}-{nanos}-{count}-{name}",
        std::process::id()
    )
}

#[cfg(test)]
mod tests {
    use super::{dir_name, unique_dir};

    #[test]
    fn names_differ_at_the_same_instant() {
        assert_ne!(dir_name("same", 1), dir_name("same", 1));
    }

    #[test]
    fn two_calls_return_different_existing_directories() {
        let first = unique_dir("twice").unwrap();
        let second = unique_dir("twice").unwrap();
        let both_exist = first.is_dir() && second.is_dir();
        let _ = std::fs::remove_dir_all(&first);
        let _ = std::fs::remove_dir_all(&second);
        assert!(both_exist);
        assert_ne!(first, second);
    }
}
