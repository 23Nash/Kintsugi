//! The owner's judge handles and each one's sync progress.

use serde::Serialize;

use crate::{Error, Pool, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: i64,
    pub judge: String,
    pub handle: String,
    pub created_at: String,
    pub last_success_at: Option<String>,
    pub last_error: Option<String>,
}

type AccountRow = (i64, String, String, String, Option<String>, Option<String>);

fn from_row((id, judge, handle, created_at, last_success_at, last_error): AccountRow) -> Account {
    Account {
        id,
        judge,
        handle,
        created_at,
        last_success_at,
        last_error,
    }
}

pub async fn list_accounts(pool: &Pool) -> Result<Vec<Account>> {
    let rows: Vec<AccountRow> = sqlx::query_as(
        "SELECT a.id, a.judge, a.handle, a.created_at, s.last_success_at, s.last_error
         FROM accounts a LEFT JOIN sync_state s ON s.account_id = a.id ORDER BY a.id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(from_row).collect())
}

pub async fn get_account(pool: &Pool, id: i64) -> Result<Account> {
    let row: Option<AccountRow> = sqlx::query_as(
        "SELECT a.id, a.judge, a.handle, a.created_at, s.last_success_at, s.last_error
         FROM accounts a LEFT JOIN sync_state s ON s.account_id = a.id WHERE a.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(from_row).ok_or(Error::NotFound)
}

fn handle_error(message: String) -> Error {
    Error::Validation {
        message,
        field: Some("handle".into()),
    }
}

/// Adds a handle. The caller checks it against the judge first, so `handle`
/// is already the judge's canonical spelling.
pub async fn add_account(pool: &Pool, judge: &str, handle: &str) -> Result<Account> {
    let handle = handle.trim();
    if handle.is_empty() {
        return Err(handle_error("enter a handle".into()));
    }
    let mut tx = pool.begin().await?;
    let id: i64 =
        sqlx::query_scalar("INSERT INTO accounts (judge, handle) VALUES (?, ?) RETURNING id")
            .bind(judge)
            .bind(handle)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| match e.as_database_error() {
                Some(db) if db.is_unique_violation() => {
                    handle_error(format!("{handle} is already added"))
                }
                Some(db) if db.is_foreign_key_violation() => Error::Validation {
                    message: format!("unknown judge {judge:?}"),
                    field: Some("judge".into()),
                },
                _ => Error::Database(e),
            })?;
    sqlx::query("INSERT INTO sync_state (account_id) VALUES (?)")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    get_account(pool, id).await
}

/// Removes a handle and its sync progress. Its synced submissions stay.
pub async fn remove_account(pool: &Pool, id: i64) -> Result<()> {
    let done = sqlx::query("DELETE FROM accounts WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if done.rows_affected() == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}
