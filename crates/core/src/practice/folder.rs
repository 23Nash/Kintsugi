//! Making and listing Solution folders.

use std::path::{Path, PathBuf};

use serde::Serialize;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;
use tokio::io::AsyncWriteExt;

use super::companion::{Task, map_url};
use super::template::{CODEFORCES_JAVA, hackerrank_java};
use crate::{Pool, Result};

/// A Solution folder as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: i64,
    pub judge: String,
    pub external_id: String,
    pub name: String,
    pub url: String,
    pub path: String,
    pub source_file: String,
    pub time_limit_ms: Option<i64>,
    pub memory_limit_mb: Option<i64>,
    pub interactive: bool,
    pub input_kind: String,
    pub output_kind: String,
    /// Why local runs are off for this problem, if they are.
    pub runs_off_reason: Option<String>,
    pub created_at: String,
}

/// Interactive problems and file input or output cannot run against Sample tests.
pub fn runs_off_reason(interactive: bool, input_kind: &str, output_kind: &str) -> Option<String> {
    if interactive {
        Some("this problem is interactive".into())
    } else if input_kind != "stdin" {
        Some(format!(
            "this problem reads its input from a {input_kind}, not stdin"
        ))
    } else if output_kind != "stdout" {
        Some(format!(
            "this problem writes its output to a {output_kind}, not stdout"
        ))
    } else {
        None
    }
}

fn folder_from_row(row: &SqliteRow) -> Result<Folder> {
    let interactive: i64 = row.try_get("interactive")?;
    let input_kind: String = row.try_get("input_kind")?;
    let output_kind: String = row.try_get("output_kind")?;
    Ok(Folder {
        id: row.try_get("id")?,
        judge: row.try_get("judge")?,
        external_id: row.try_get("external_id")?,
        name: row.try_get("name")?,
        url: row.try_get("url")?,
        path: row.try_get("path")?,
        source_file: row.try_get("source_file")?,
        time_limit_ms: row.try_get("time_limit_ms")?,
        memory_limit_mb: row.try_get("memory_limit_mb")?,
        interactive: interactive != 0,
        runs_off_reason: runs_off_reason(interactive != 0, &input_kind, &output_kind),
        input_kind,
        output_kind,
        created_at: row.try_get("created_at")?,
    })
}

/// Every folder, newest first.
pub async fn list_folders(pool: &Pool) -> Result<Vec<Folder>> {
    let rows = sqlx::query("SELECT * FROM solution_folders ORDER BY created_at DESC, id DESC")
        .fetch_all(pool)
        .await?;
    rows.iter().map(folder_from_row).collect()
}

/// One folder by id. `NotFound` when there is none.
pub async fn folder_by_id(pool: &Pool, id: i64) -> Result<Folder> {
    let row = sqlx::query("SELECT * FROM solution_folders WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(crate::Error::NotFound)?;
    folder_from_row(&row)
}

/// The folder for a problem, if the owner started one.
pub async fn folder_for_problem(
    pool: &Pool,
    judge: &str,
    external_id: &str,
) -> Result<Option<Folder>> {
    let row = sqlx::query("SELECT * FROM solution_folders WHERE judge = ? AND external_id = ?")
        .bind(judge)
        .bind(external_id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(folder_from_row).transpose()
}

/// Creates the file only when it is missing. Never overwrites, never deletes.
async fn write_if_missing(path: &Path, contents: &str) -> Result<()> {
    let opened = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .await;
    match opened {
        Ok(mut file) => {
            file.write_all(contents.as_bytes()).await?;
            file.flush().await?;
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Handles one received problem: maps the URL, makes the folder with the
/// template and Sample tests (only missing files), and stores the row. A stored
/// folder keeps its path, and is created again there if the owner deleted it.
pub async fn receive(pool: &Pool, default_root: &Path, task: &Task) -> Result<Folder> {
    let problem = map_url(&task.url)?;
    let stored: Option<String> =
        sqlx::query_scalar("SELECT path FROM solution_folders WHERE judge = ? AND external_id = ?")
            .bind(problem.judge)
            .bind(&problem.external_id)
            .fetch_optional(pool)
            .await?;
    let path = match stored {
        Some(path) => PathBuf::from(path),
        None => {
            let chosen: Option<String> =
                sqlx::query_scalar("SELECT solutions_root FROM settings WHERE id = 1")
                    .fetch_one(pool)
                    .await?;
            let root = chosen.map_or_else(|| default_root.to_path_buf(), PathBuf::from);
            root.join(problem.judge).join(&problem.dir_name)
        }
    };

    tokio::fs::create_dir_all(&path).await?;
    let template = if problem.judge == "hackerrank" {
        hackerrank_java()
    } else {
        CODEFORCES_JAVA.to_owned()
    };
    write_if_missing(&path.join(problem.source_file), &template).await?;
    for (n, sample) in task.tests.iter().enumerate() {
        let n = n + 1;
        write_if_missing(&path.join(format!("{n}.in")), &sample.input).await?;
        write_if_missing(&path.join(format!("{n}.out")), &sample.output).await?;
    }

    let kind = |io: &Option<super::companion::IoKind>, default: &str| {
        io.as_ref()
            .map_or_else(|| default.to_owned(), |io| io.kind.clone())
    };
    sqlx::query(
        "INSERT INTO solution_folders
             (judge, external_id, name, url, path, source_file, time_limit_ms,
              memory_limit_mb, interactive, input_kind, output_kind)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (judge, external_id) DO NOTHING",
    )
    .bind(problem.judge)
    .bind(&problem.external_id)
    .bind(&task.name)
    .bind(&task.url)
    .bind(path.to_string_lossy().into_owned())
    .bind(problem.source_file)
    .bind(task.time_limit.map(|v| v.round() as i64))
    .bind(task.memory_limit.map(|v| v.round() as i64))
    .bind(task.interactive)
    .bind(kind(&task.input, "stdin"))
    .bind(kind(&task.output, "stdout"))
    .execute(pool)
    .await?;

    let row = sqlx::query("SELECT * FROM solution_folders WHERE judge = ? AND external_id = ?")
        .bind(problem.judge)
        .bind(&problem.external_id)
        .fetch_one(pool)
        .await?;
    folder_from_row(&row)
}

#[cfg(test)]
mod tests {
    use super::runs_off_reason;

    #[test]
    fn runs_are_off_for_interactive_and_file_io_only() {
        assert_eq!(runs_off_reason(false, "stdin", "stdout"), None);
        assert!(
            runs_off_reason(true, "stdin", "stdout")
                .unwrap()
                .contains("interactive")
        );
        assert!(
            runs_off_reason(false, "file", "stdout")
                .unwrap()
                .contains("input")
        );
        assert!(
            runs_off_reason(false, "stdin", "file")
                .unwrap()
                .contains("output")
        );
    }
}
