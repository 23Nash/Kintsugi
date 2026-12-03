use tracker_core::accounts::{add_account, list_accounts, remove_account};
use tracker_core::settings::{
    effective_solutions_root, get_settings, set_daily_cap, set_level_override, set_listener_port,
    set_solutions_root,
};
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
async fn practice_settings_default_to_port_1327_and_the_documents_root() {
    let pool = open_in_memory().await.unwrap();
    let s = get_settings(&pool).await.unwrap();
    assert_eq!((s.listener_port, s.solutions_root), (1327, None));
}

#[tokio::test]
async fn listener_port_is_checked_to_1024_through_65535() {
    let pool = open_in_memory().await.unwrap();
    for bad in [0, 1023, 65536] {
        assert!(matches!(
            set_listener_port(&pool, bad).await,
            Err(Error::Validation { .. })
        ));
    }
    let low = set_listener_port(&pool, 1024).await.unwrap();
    assert_eq!(low.listener_port, 1024);
    let high = set_listener_port(&pool, 65535).await.unwrap();
    assert_eq!(high.listener_port, 65535);
}

#[tokio::test]
async fn solutions_root_needs_a_full_path_and_none_restores_the_default() {
    let pool = open_in_memory().await.unwrap();
    assert!(matches!(
        set_solutions_root(&pool, Some("code/solutions")).await,
        Err(Error::Validation { .. })
    ));
    let full = std::env::temp_dir();
    let full = full.to_str().unwrap();
    let s = set_solutions_root(&pool, Some(full)).await.unwrap();
    assert_eq!(s.solutions_root.as_deref(), Some(full));
    let cleared = set_solutions_root(&pool, None).await.unwrap();
    assert_eq!(cleared.solutions_root, None);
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

#[tokio::test]
async fn the_effective_solutions_root_is_the_chosen_one_else_the_default() {
    let pool = open_in_memory().await.unwrap();
    let default = std::path::Path::new("default-root");
    assert_eq!(
        effective_solutions_root(&pool, default).await.unwrap(),
        default
    );

    let chosen = std::env::temp_dir().join("chosen-root");
    set_solutions_root(&pool, chosen.to_str()).await.unwrap();
    assert_eq!(
        effective_solutions_root(&pool, default).await.unwrap(),
        chosen
    );

    set_solutions_root(&pool, None).await.unwrap();
    assert_eq!(
        effective_solutions_root(&pool, default).await.unwrap(),
        default
    );
}

#[tokio::test]
async fn level_override_starts_clear_and_can_be_set_and_cleared() {
    let pool = open_in_memory().await.unwrap();
    assert_eq!(get_settings(&pool).await.unwrap().level_override, None);
    let set = set_level_override(&pool, Some(1450)).await.unwrap();
    assert_eq!(set.level_override, Some(1450));
    assert_eq!(
        get_settings(&pool).await.unwrap().level_override,
        Some(1450)
    );
    let cleared = set_level_override(&pool, None).await.unwrap();
    assert_eq!(cleared.level_override, None);
}

#[tokio::test]
async fn level_override_is_checked_to_0_through_4000() {
    let pool = open_in_memory().await.unwrap();
    for bad in [-1, 4001] {
        assert!(matches!(
            set_level_override(&pool, Some(bad)).await,
            Err(Error::Validation { field: Some(ref f), .. }) if f == "levelOverride"
        ));
    }
    assert_eq!(
        set_level_override(&pool, Some(0))
            .await
            .unwrap()
            .level_override,
        Some(0)
    );
    assert_eq!(
        set_level_override(&pool, Some(4000))
            .await
            .unwrap()
            .level_override,
        Some(4000)
    );
}
