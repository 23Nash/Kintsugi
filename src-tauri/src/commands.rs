//! Thin commands: argument handling and error mapping only.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, State};
use tracker_core::accounts::Account;
use tracker_core::practice::{Folder, FolderReport, JdkStatus, JdkToolchain, RunReport};
use tracker_core::review::{OwnerAction, ProblemDetail, ProblemSummary, TodayQueue};
use tracker_core::settings::Settings;
use tracker_core::sync::codeforces::{self, Codeforces};
use tracker_core::sync::http::ReqwestFetcher;
use tracker_core::{Health, Pool};

use crate::error::CommandError;
use crate::practice::{PracticeState, PracticeStatus, RUN_EVENT, ZedStatus};
use crate::state::{DbState, Judges};
use crate::sync::{STATUS_EVENT, StartSync, SyncSlot, SyncStatus};

/// The only place the shell reads the clock.
fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[tauri::command]
pub async fn health(db: State<'_, DbState>) -> Result<Health, CommandError> {
    Ok(tracker_core::health(db.pool()?).await?)
}

#[tauri::command]
pub async fn list_accounts(db: State<'_, DbState>) -> Result<Vec<Account>, CommandError> {
    Ok(tracker_core::accounts::list_accounts(db.pool()?).await?)
}

/// Checks the handle on Codeforces, then stores the judge's spelling.
#[tauri::command]
pub async fn add_account(
    db: State<'_, DbState>,
    judges: State<'_, Judges>,
    handle: String,
) -> Result<Account, CommandError> {
    let pool = db.pool()?;
    let canonical = judges.codeforces()?.canonical_handle(&handle).await?;
    Ok(tracker_core::accounts::add_account(pool, codeforces::JUDGE, &canonical).await?)
}

#[tauri::command]
pub async fn remove_account(db: State<'_, DbState>, id: i64) -> Result<(), CommandError> {
    Ok(tracker_core::accounts::remove_account(db.pool()?, id).await?)
}

#[tauri::command]
pub async fn get_settings(db: State<'_, DbState>) -> Result<Settings, CommandError> {
    Ok(tracker_core::settings::get_settings(db.pool()?).await?)
}

#[tauri::command]
pub async fn set_daily_cap(db: State<'_, DbState>, cap: i64) -> Result<Settings, CommandError> {
    Ok(tracker_core::settings::set_daily_cap(db.pool()?, cap).await?)
}

#[tauri::command]
pub async fn set_track_failures_since(
    db: State<'_, DbState>,
    date: Option<String>,
) -> Result<Settings, CommandError> {
    Ok(tracker_core::settings::set_track_failures_since(db.pool()?, date.as_deref()).await?)
}

#[tauri::command]
pub fn sync_status(slot: State<'_, Arc<SyncSlot>>) -> SyncStatus {
    slot.current()
}

/// Starts a sync of every account in the background and returns at once.
#[tauri::command]
pub async fn start_sync(
    app: AppHandle,
    db: State<'_, DbState>,
    judges: State<'_, Judges>,
    slot: State<'_, Arc<SyncSlot>>,
) -> Result<StartSync, CommandError> {
    let pool = db.pool()?.clone();
    let client = judges.codeforces()?;
    let Some(status) = slot.begin() else {
        return Ok(StartSync {
            already_running: true,
        });
    };
    emit(&app, &status);
    let slot = Arc::clone(&slot);
    tauri::async_runtime::spawn(run_sync(app, pool, client, slot));
    Ok(StartSync {
        already_running: false,
    })
}

fn emit(app: &AppHandle, status: &SyncStatus) {
    if let Err(error) = app.emit(STATUS_EVENT, status) {
        log::warn!("cannot emit {STATUS_EVENT}: {error}");
    }
}

async fn run_sync(
    app: AppHandle,
    pool: Pool,
    client: Arc<Codeforces<ReqwestFetcher>>,
    slot: Arc<SyncSlot>,
) {
    match tracker_core::accounts::list_accounts(&pool).await {
        Ok(accounts) => {
            for account in accounts.iter().filter(|a| a.judge == codeforces::JUDGE) {
                let before = slot.current();
                let base = (before.fetched, before.inserted);
                let result =
                    tracker_core::sync::sync_codeforces_account(&pool, &client, account.id, |p| {
                        emit(&app, &slot.progress(base, p.fetched, p.inserted))
                    })
                    .await;
                match result {
                    Ok(summary) => log::info!(
                        "synced {}: {} new, {} updated",
                        account.handle,
                        summary.inserted,
                        summary.updated
                    ),
                    Err(error) => {
                        log::warn!("sync of {} failed: {error}", account.handle);
                        emit(
                            &app,
                            &slot.fail_account(format!("{}: {error}", account.handle)),
                        );
                    }
                }
            }
        }
        Err(error) => {
            log::error!("cannot list accounts for sync: {error}");
            emit(&app, &slot.fail_account(error.to_string()));
        }
    }
    match tracker_core::sync::problemset::refresh_problemset(&pool, &client, now_secs()).await {
        Ok(refresh) => log::info!("problem list: {refresh:?}"),
        Err(error) => {
            log::warn!("problem list refresh failed: {error}");
            emit(
                &app,
                &slot.warn(format!("Problem list not refreshed: {error}")),
            );
        }
    }
    let finished = slot.finish(tracker_core::time::iso_from_unix(now_secs()));
    emit(&app, &finished);
}

#[tauri::command]
pub async fn list_problems(db: State<'_, DbState>) -> Result<Vec<ProblemSummary>, CommandError> {
    Ok(tracker_core::review::list_problems(db.pool()?).await?)
}

#[tauri::command]
pub async fn get_problem(db: State<'_, DbState>, id: i64) -> Result<ProblemDetail, CommandError> {
    Ok(tracker_core::review::get_problem(db.pool()?, id).await?)
}

/// `utc_offset_secs` is east of UTC: the frontend sends `-getTimezoneOffset() * 60`.
#[tauri::command]
pub async fn today_queue(
    db: State<'_, DbState>,
    utc_offset_secs: i32,
) -> Result<TodayQueue, CommandError> {
    Ok(tracker_core::review::today_queue(db.pool()?, now_secs(), utc_offset_secs).await?)
}

#[tauri::command]
pub async fn record_action(
    db: State<'_, DbState>,
    problem_id: i64,
    action: OwnerAction,
    utc_offset_secs: i32,
) -> Result<(), CommandError> {
    Ok(tracker_core::review::record_action(
        db.pool()?,
        problem_id,
        action,
        now_secs(),
        utc_offset_secs,
    )
    .await?)
}

/// The listener state and the folder root in force.
#[tauri::command]
pub async fn practice_status(
    db: State<'_, DbState>,
    practice: State<'_, PracticeState>,
) -> Result<PracticeStatus, CommandError> {
    let settings = tracker_core::settings::get_settings(db.pool()?).await?;
    let root = settings
        .solutions_root
        .unwrap_or_else(|| practice.default_root().to_string_lossy().into_owned());
    let jdk = tauri::async_runtime::spawn_blocking(JdkStatus::locate)
        .await
        .map_err(|e| tracker_core::Error::Io(std::io::Error::other(e.to_string())))?;
    Ok(PracticeStatus {
        listener: practice.listener_status(),
        solutions_root: root,
        zed: ZedStatus::locate(),
        jdk,
    })
}

/// Every Solution folder, newest first.
#[tauri::command]
pub async fn list_folders(db: State<'_, DbState>) -> Result<Vec<Folder>, CommandError> {
    Ok(tracker_core::practice::list_folders(db.pool()?).await?)
}

/// A Solution folder with its latest Local run report, if it has run this launch.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderDetail {
    pub folder: Folder,
    pub report: Option<RunReport>,
}

/// One folder and its latest report (kept in memory only).
#[tauri::command]
pub async fn get_folder(
    db: State<'_, DbState>,
    practice: State<'_, PracticeState>,
    id: i64,
) -> Result<FolderDetail, CommandError> {
    let folder = tracker_core::practice::folder_by_id(db.pool()?, id).await?;
    let report = practice.reports().get(folder.id);
    Ok(FolderDetail { folder, report })
}

/// Compiles the folder's source and runs every Sample test. Keeps the report,
/// emits `practice://run` and returns it. A missing JDK is `toolMissing`.
/// Never writes to the database: a Local run changes no problem's state.
#[tauri::command]
pub async fn run_tests(
    app: AppHandle,
    db: State<'_, DbState>,
    practice: State<'_, PracticeState>,
    folder_id: i64,
) -> Result<RunReport, CommandError> {
    let folder = tracker_core::practice::folder_by_id(db.pool()?, folder_id).await?;
    let report = match RunReport::disabled_for(&folder) {
        Some(disabled) => disabled,
        None => {
            let toolchain = tauri::async_runtime::spawn_blocking(JdkToolchain::locate)
                .await
                .map_err(|e| tracker_core::Error::Io(std::io::Error::other(e.to_string())))??;
            let build = tracker_core::practice::build_dir(practice.cache_dir(), folder.id);
            tracker_core::practice::run_folder(&folder, &toolchain, &build).await?
        }
    };
    practice.reports().set(folder.id, report.clone());
    let _ = app.emit(
        RUN_EVENT,
        FolderReport {
            folder_id: folder.id,
            report: report.clone(),
        },
    );
    Ok(report)
}

/// Opens a Solution folder and its source file in Zed, and returns at once.
/// A missing Zed is a `toolMissing` error.
#[tauri::command]
pub async fn open_in_zed(db: State<'_, DbState>, folder_id: i64) -> Result<(), CommandError> {
    let folder = tracker_core::practice::folder_by_id(db.pool()?, folder_id).await?;
    Ok(tracker_core::practice::open_in_zed(
        std::path::Path::new(&folder.path),
        &folder.source_file,
    )?)
}

/// Opens a problem's page in the browser. The URL is built from the judge's
/// stored base URL; the caller passes only the judge and the problem id.
#[tauri::command]
pub async fn open_problem_page(
    app: AppHandle,
    db: State<'_, DbState>,
    judge: String,
    external_id: String,
) -> Result<(), CommandError> {
    let url = tracker_core::practice::problem_page_url(db.pool()?, &judge, &external_id).await?;
    tauri_plugin_opener::OpenerExt::opener(&app)
        .open_url(url, None::<&str>)
        .map_err(|e| tracker_core::Error::Upstream(format!("cannot open the browser: {e}")))?;
    Ok(())
}

/// Sets where new Solution folders go, or restores the default with null.
#[tauri::command]
pub async fn set_solutions_root(
    db: State<'_, DbState>,
    path: Option<String>,
) -> Result<Settings, CommandError> {
    Ok(tracker_core::settings::set_solutions_root(db.pool()?, path.as_deref()).await?)
}

/// Saves the port and restarts the listener on it.
#[tauri::command]
pub async fn set_listener_port(
    db: State<'_, DbState>,
    practice: State<'_, PracticeState>,
    port: i64,
) -> Result<Settings, CommandError> {
    let settings = tracker_core::settings::set_listener_port(db.pool()?, port).await?;
    // Validated to 1024..=65535 above, so the conversion cannot fail.
    if let Ok(port) = u16::try_from(settings.listener_port) {
        practice.restart(port).await;
    }
    Ok(settings)
}
