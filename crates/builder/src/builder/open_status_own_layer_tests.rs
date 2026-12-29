// codechi:test zit
mod integration {
    use super::super::builder_test_support::layered_repo;
    use ::repo_state::git::temp_dir;
    use ::store::registry::Registry;

    #[test]
    fn zit_open_status_own_layer_reports_busy_registry() {
        let root = layered_repo("status-own-layer-busy");
        let state = temp_dir("status-own-layer-busy-state");
        drop(Registry::open_rebuilding(&state, 100).unwrap());
        let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
        connection.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();

        match crate::open_status_own_layer(&state, &root, None) {
            Some(Err(error)) => assert!(error.is_busy(), "{error:?}"),
            Some(Ok(_)) => panic!("expected a busy error, got an open layer"),
            None => panic!("expected a busy error, got no layer"),
        }
    }
}
