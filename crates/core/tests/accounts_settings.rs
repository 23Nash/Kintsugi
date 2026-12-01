use tracker_core::accounts::{add_account, list_accounts, remove_account};
use tracker_core::settings::{get_settings, set_daily_cap};
use tracker_core::{Error, open_in_memory};

#[tokio::test]
async fn add_list_and_remove_an_account() {
    let pool = open_in_memory().await.unwrap();

    let added = add_account(&pool, "codeforces", "  tourist ")
        .await
        .unwrap();
    let listed = list_accounts(&pool).await.unwrap();

    assert_eq!(added.handle, "tourist");
    assert_eq!(added.last_success_at, None);
    assert_eq!(listed, vec![added.clone()]);

    remove_account(&pool, added.id).await.unwrap();
    assert!(list_accounts(&pool).await.unwrap().is_empty());
    let sync_rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sync_state")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sync_rows, 0);
}

#[tokio::test]
async fn duplicate_handle_ignoring_case_is_rejected_on_the_handle_field() {
    let pool = open_in_memory().await.unwrap();
    add_account(&pool, "codeforces", "Tourist").await.unwrap();

    let err = add_account(&pool, "codeforces", "tourist")
        .await
        .unwrap_err();

    match err {
        Error::Validation { field, .. } => assert_eq!(field.as_deref(), Some("handle")),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn empty_handle_and_unknown_judge_are_rejected() {
    let pool = open_in_memory().await.unwrap();
    assert!(matches!(
        add_account(&pool, "codeforces", "  ").await,
        Err(Error::Validation { .. })
    ));
    assert!(matches!(
        add_account(&pool, "nojudge", "x").await,
        Err(Error::Validation { .. })
    ));
}

#[tokio::test]
async fn removing_a_missing_account_is_not_found() {
    let pool = open_in_memory().await.unwrap();
    assert!(matches!(
        remove_account(&pool, 42).await,
        Err(Error::NotFound)
    ));
}

#[tokio::test]
async fn settings_start_at_the_provisional_defaults() {
    let pool = open_in_memory().await.unwrap();
    let s = get_settings(&pool).await.unwrap();
    assert_eq!(
        (s.daily_cap, s.struggle_threshold, s.session_gap_secs),
        (3, 2, 4 * 3600)
    );
}

#[tokio::test]
async fn daily_cap_is_checked_and_stored() {
    let pool = open_in_memory().await.unwrap();
    assert!(matches!(
        set_daily_cap(&pool, 0).await,
        Err(Error::Validation { .. })
    ));
    assert_eq!(set_daily_cap(&pool, 5).await.unwrap().daily_cap, 5);
    assert_eq!(get_settings(&pool).await.unwrap().daily_cap, 5);
}
