// codechi:test rit
mod integration {
    use super::super::lock_repair::LockRepair;
    use super::super::repair_lock::repair_lock;
    use ::shared::test_support::TempDir;
    use ::store::location::DEFAULT_INDEX_DIR;

    #[test]
    fn rit_absent_lock_returns_none() {
        let tmp = TempDir::new("repair-absent");
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::None { lock_path: tmp.join(DEFAULT_INDEX_DIR).join("ccting.lock") });
    }

    #[test]
    fn rit_stale_lock_is_removed() {
        let tmp = TempDir::new("repair-stale");
        std::fs::create_dir_all(tmp.join(DEFAULT_INDEX_DIR)).unwrap();
        let lock = tmp.join(DEFAULT_INDEX_DIR).join("ccting.lock");
        std::fs::write(&lock, "stale\n").unwrap();
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::Removed { lock_path: lock.clone() });
        assert!(!lock.exists());
    }

    #[test]
    fn rit_live_process_holds_lock() {
        let tmp = TempDir::new("repair-live");
        std::fs::create_dir_all(tmp.join(DEFAULT_INDEX_DIR)).unwrap();
        let lock = tmp.join(DEFAULT_INDEX_DIR).join("ccting.lock");
        let pid = std::process::id();
        let raw = format!("{pid}\n");
        std::fs::write(&lock, &raw).unwrap();
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::Held { lock_path: lock.clone(), pid, message: format!("{} is held by a live process (pid {pid}); nothing removed.", lock.display()) });
        assert_eq!(std::fs::read_to_string(lock).unwrap(), raw);
    }

    #[test]
    fn rit_foreign_mode_less_copied_record_is_removed() {
        // The copied-index rule reads the project's Ting index identity; a one-link file there is that index.
        // The record names another root and other ids, so it is a copied lock.
        let tmp = TempDir::new("repair-foreign");
        std::fs::create_dir_all(tmp.join(DEFAULT_INDEX_DIR)).unwrap();
        std::fs::write(::store::location::database_path_in(&tmp.path, None), "").unwrap();
        let lock = tmp.join(DEFAULT_INDEX_DIR).join("ccting.lock");
        let pid = std::process::id();
        std::fs::write(&lock, format!("{pid}\n{{\"pid\":{pid},\"root\":\"/elsewhere\",\"dirId\":\"different-dir\",\"dbId\":\"different-db\"}}\n")).unwrap();
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::Removed { lock_path: lock.clone() });
        assert!(!lock.exists());
    }

    #[test]
    fn rit_unstamped_mode_less_record_defers_to_live_pid() {
        let tmp = TempDir::new("repair-unstamped");
        std::fs::create_dir_all(tmp.join(DEFAULT_INDEX_DIR)).unwrap();
        let lock = tmp.join(DEFAULT_INDEX_DIR).join("ccting.lock");
        let pid = std::process::id();
        let raw = format!("{pid}\n{{\"pid\":{pid}}}\n");
        std::fs::write(&lock, &raw).unwrap();
        assert_eq!(repair_lock(&tmp.path).unwrap(), LockRepair::Held { lock_path: lock.clone(), pid, message: format!("{} is held by a live process (pid {pid}); nothing removed.", lock.display()) });
        assert_eq!(std::fs::read_to_string(lock).unwrap(), raw);
    }

    #[test]
    fn rit_directory_in_place_of_lock_returns_error() {
        let tmp = TempDir::new("repair-directory");
        std::fs::create_dir_all(tmp.join(DEFAULT_INDEX_DIR).join("ccting.lock")).unwrap();
        assert!(repair_lock(&tmp.path).is_err());
    }
}
