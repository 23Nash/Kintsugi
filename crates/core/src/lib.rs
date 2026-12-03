//! Domain logic and database access for kintsugi.
//!
//! This crate must never depend on Tauri, so a server can reuse it later.

pub mod accounts;
pub mod db;
pub mod error;
pub mod insights;
pub mod practice;
pub mod review;
pub mod settings;
pub mod sync;
pub mod time;
pub mod tracker;

#[cfg(test)]
mod test_dir;

pub use db::{Health, Pool, health, migration_count, open, open_in_memory};
pub use error::{Error, Result};
