// codechi:test zit

mod integration {
    use persistence_kit::create_install_key;
    use persistence_kit::InstallKeyBackup;
    use persistence_kit::SqliteStorage;
    use persistence_kit::Storage;

    use crate::database::base::admit_restoring_key::admit_restoring_key;
    use crate::database::base::kit_configuration::kit_configuration;
    use crate::database::base::kit_open_error::kit_open_error;
    use crate::schema::store_schema;
    use crate::schema::STORE_KIT_ID;
    use crate::schema::STORE_SCHEMA_VERSION;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_a_missing_db_key_is_restored_from_its_backup_record_before_admission() {
        let root = TestDir::new("admit-restoring-key");
        let index = root.join("index");
        std::fs::create_dir(&index).unwrap();
        let path = index.join("ccting.db");
        let key_file = index.join("db.key");
        let backup = InstallKeyBackup::Directory(root.join("backup"));
        let key = create_install_key(&index, &backup).unwrap();
        let config = kit_configuration(&path, 1.0)
            .unwrap()
            .with_install_key_backup(backup);
        SqliteStorage::new(config.clone())
            .unwrap()
            .open(&store_schema())
            .unwrap();
        assert_ne!(&std::fs::read(&path).unwrap()[..16], b"SQLite format 3\0", "fixture is encrypted");
        std::fs::remove_file(&key_file).unwrap();

        let storage = admit_restoring_key(config.clone(), &path)
            .expect("admitted after the key is restored")
            .expect("the file exists");
        assert_eq!(storage.current_schema_version_for(STORE_KIT_ID).unwrap(), STORE_SCHEMA_VERSION);
        assert_eq!(std::fs::read(&key_file).unwrap(), key);
        drop(storage);

        std::fs::remove_file(&key_file).unwrap();
        let no_record = config.with_install_key_backup(InstallKeyBackup::Directory(root.join("empty")));
        let Err(error) = admit_restoring_key(no_record, &path) else {
            panic!("no key and no backup record is refused");
        };
        assert!(kit_open_error(error, &path).is_not_a_database());
        assert!(!key_file.exists());
    }
}
