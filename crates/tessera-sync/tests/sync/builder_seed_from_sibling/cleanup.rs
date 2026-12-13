use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_s124_seed_rejects_indexed_target_without_changing_any_target_files", move || {
        let root = TempDir::new("seed-target-taken");
        let source = root.join("source");
        let target = root.join("target");
        std::fs::create_dir(&source).unwrap();
        std::fs::create_dir(&target).unwrap();
        for path in [&source, &target] {
            let store = Store::open_writer(&database_path(path)).unwrap();
            store.set_metadata("fixture", "value", 1).unwrap();
        }
        let dir = index_dir(&target);
        std::fs::write(dir.join("foreign"), b"foreign").unwrap();
        let before = snapshot(&dir);
        assert_eq!(seed_from_sibling(&target, &source, None, None), Err(SeedError::TargetTaken(target.clone())));
        assert_eq!(snapshot(&dir), before);
    });

    cases.check("rit_s124_seed_failure_keeps_preexisting_target_files", move || {
        let root = TempDir::new("seed-failure-existing");
        let source = root.join("source");
        let target = root.join("target");
        std::fs::create_dir(&source).unwrap();
        std::fs::create_dir(&target).unwrap();
        let source_db = database_path(&source);
        std::fs::create_dir_all(source_db.parent().unwrap()).unwrap();
        std::fs::write(source_db, b"not a database").unwrap();
        let dir = index_dir(&target);
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join(".gitignore"), b"user ignore").unwrap();
        std::fs::write(dir.join("foreign"), b"foreign").unwrap();
        let before = snapshot(&dir);
        assert!(seed_from_sibling(&target, &source, None, None).is_err());
        assert_eq!(snapshot(&dir), before);
    });

    cases.check("rit_s124_seed_failure_removes_new_empty_data_directory", move || {
        let root = TempDir::new("seed-failure-new");
        let source = root.join("source");
        let target = root.join("target");
        std::fs::create_dir(&source).unwrap();
        std::fs::create_dir(&target).unwrap();
        let source_db = database_path(&source);
        std::fs::create_dir_all(source_db.parent().unwrap()).unwrap();
        std::fs::write(source_db, b"not a database").unwrap();
        assert!(seed_from_sibling(&target, &source, None, None).is_err());
        assert!(!index_dir(&target).exists());
    });
}
