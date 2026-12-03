//! Tauri shell: startup, managed state, thin commands.
//! No domain logic or SQL here; that lives in `tracker-core`.

mod commands;
// Public so the kinds reserved for later milestones are not dead code.
pub mod error;
mod practice;
mod state;
mod sync;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tauri::Manager;
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

use crate::practice::PracticeState;
use crate::state::{DbState, Judges};
use crate::sync::SyncSlot;

const DB_FILE_NAME: &str = "kintsugi.db";
const DEV_DB_FILE_NAME: &str = "kintsugi-dev.db";
const LOG_MAX_FILE_BYTES: u128 = 1_000_000;
const LOG_FILES_KEPT: usize = 5;
const DB_PATH_ENV: &str = "KINTSUGI_DB_PATH";

/// Picks the database path. The override wins in any build; otherwise debug
/// builds use the dev database so running the app never touches real data.
fn db_path(app_data_dir: &Path, is_debug: bool, env_override: Option<&str>) -> PathBuf {
    match env_override {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ if is_debug => app_data_dir.join(DEV_DB_FILE_NAME),
        _ => app_data_dir.join(DB_FILE_NAME),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    install_panic_hook();
    let result = tauri::Builder::default()
        .plugin(log_plugin())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let db = tauri::async_runtime::block_on(open_database(app.handle()));
            let practice = tauri::async_runtime::block_on(start_practice(app.handle(), &db));
            app.manage(db);
            app.manage(practice);
            app.manage(Judges::new());
            app.manage(Arc::new(SyncSlot::default()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::health,
            commands::list_accounts,
            commands::add_account,
            commands::remove_account,
            commands::get_settings,
            commands::set_daily_cap,
            commands::set_level_override,
            commands::set_track_failures_since,
            commands::sync_status,
            commands::start_sync,
            commands::list_problems,
            commands::get_problem,
            commands::today_queue,
            commands::get_topic_report,
            commands::record_action,
            commands::practice_status,
            commands::list_folders,
            commands::open_in_zed,
            commands::get_folder,
            commands::run_tests,
            commands::open_problem_page,
            commands::set_solutions_root,
            commands::set_listener_port,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("error while running tauri application: {error}");
        std::process::exit(1);
    }
}

/// Log plugin: log dir and stdout, Info in release, Debug in debug builds,
/// sqlx at Warn, rotating at about 1 MB and keeping a few files.
fn log_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    let level = if cfg!(debug_assertions) {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .targets([
            Target::new(TargetKind::LogDir { file_name: None }),
            Target::new(TargetKind::Stdout),
        ])
        .level(level)
        .level_for("sqlx", log::LevelFilter::Warn)
        .max_file_size(LOG_MAX_FILE_BYTES)
        .rotation_strategy(RotationStrategy::KeepSome(LOG_FILES_KEPT))
        .build()
}

/// Logs the panic message and location, then runs the previous hook.
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("panic: {info}");
        previous(info);
    }));
}

/// Starts the Companion listener once the database is open. A busy port or a
/// missing database leaves the app running; the status says why.
async fn start_practice(app: &tauri::AppHandle, db: &DbState) -> PracticeState {
    let paths = app.path();
    let fallback = paths.app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
    let root = practice::default_root(paths.document_dir().ok(), fallback.clone());
    let cache = paths
        .app_cache_dir()
        .unwrap_or_else(|_| fallback.join("cache"));
    let DbState::Ready(pool) = db else {
        return PracticeState::unavailable(root, cache);
    };
    let port = match tracker_core::settings::get_settings(pool).await {
        Ok(settings) => u16::try_from(settings.listener_port).ok(),
        Err(error) => {
            log::error!("cannot read the listener port: {error}");
            None
        }
    };
    match port {
        Some(port) => PracticeState::start(app.clone(), pool.clone(), root, cache, port).await,
        None => PracticeState::unavailable(root, cache),
    }
}

/// Opens the database in the app data directory. A failure is kept in state
/// so the window still opens and the page can show the error.
async fn open_database(app: &tauri::AppHandle) -> DbState {
    let dir = match app.path().app_data_dir() {
        Ok(dir) => dir,
        Err(error) => {
            let message = format!("cannot resolve app data directory: {error}");
            log::error!("{message}");
            return DbState::Failed(message);
        }
    };
    if let Err(error) = std::fs::create_dir_all(&dir) {
        let message = format!("cannot create {}: {error}", dir.display());
        log::error!("{message}");
        return DbState::Failed(message);
    }
    let env_override = std::env::var(DB_PATH_ENV).ok();
    let path = db_path(&dir, cfg!(debug_assertions), env_override.as_deref());
    log::info!("database path: {}", path.display());
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        let message = format!("cannot create {}: {error}", parent.display());
        log::error!("{message}");
        return DbState::Failed(message);
    }
    match tracker_core::open(&path).await {
        Ok(pool) => DbState::Ready(pool),
        Err(error) => {
            let message = format!("cannot open {}: {error}", path.display());
            log::error!("{message}");
            DbState::Failed(message)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_database_path_by_build_and_override() {
        let dir = Path::new("data");
        let custom = "elsewhere/scratch.db";
        let cases = [
            (true, None, dir.join("kintsugi-dev.db")),
            (false, None, dir.join("kintsugi.db")),
            (true, Some(custom), PathBuf::from(custom)),
            (false, Some(custom), PathBuf::from(custom)),
        ];
        for (is_debug, env_override, expected) in cases {
            assert_eq!(db_path(dir, is_debug, env_override), expected);
        }
    }
}
