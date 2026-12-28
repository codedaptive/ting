// codechi:test zit
mod integration {
    use crate::database::registry::status_storage::status_storage;
    use crate::database::registry::Registry;
    use crate::test_dir::TestDir;

    #[test]
    fn status_storage_waits_zero_millis() {
        let dir = TestDir::new("registry-status-zero-timeout");
        let state = dir.join("state");
        drop(Registry::open_rebuilding(&state, 100).unwrap());
        let storage = status_storage(&state).unwrap();
        assert_eq!(storage.busy_timeout_millis().unwrap(), 0);
    }
}
