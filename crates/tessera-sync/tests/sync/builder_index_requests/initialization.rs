use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_init_builds_a_new_root_and_answers_when_done", move || {
        let tree = temp_tree("builder-init-new");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let guard = client(&tree.root.join("state"));
        let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap();

        let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
            panic!("expected a completed build: {answer:?}")
        };
        assert!(!schemaless_rebuilt);
        assert!(build.success);
        assert_eq!(build.files_indexed, 1);
        assert!(database_path(&repo).is_file());
        assert!(has_file(&repo, "src/a.rs"));
    });

    cases.check("zit_init_makes_the_folder_and_its_gitignore", move || {
        let tree = temp_tree("builder-init-folder");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let guard = client(&tree.root.join("state"));
        assert!(matches!(guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap(), InitAnswer::Built { .. }));

        let folder = repo.join(DEFAULT_INDEX_DIR);
        assert!(folder.is_dir());
        assert_eq!(std::fs::read_to_string(folder.join(".gitignore")).unwrap(), GITIGNORE_CONTENT);
    });

    cases.check("zit_init_on_an_initialized_root_answers_already_initialized", move || {
        let tree = temp_tree("builder-init-existing");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        index(&repo);
        let store = Store::open_writer(&database_path(&repo)).unwrap();
        store.set_metadata("init_test_marker", "preserved", 1).unwrap();
        store.close().unwrap();
        let root = repo.to_string_lossy().into_owned();
        let guard = client(&tree.root.join("state"));

        assert_eq!(
            guard.client.as_ref().unwrap().init(&root).unwrap(),
            InitAnswer::AlreadyInitialized { root: root.clone() }
        );
        assert_eq!(guard.client.as_ref().unwrap().ensure(&root, None), EnsureOutcome::Ready { root });
        assert_eq!(
            Store::open_reader(&database_path(&repo)).unwrap().metadata("init_test_marker").unwrap().as_deref(),
            Some("preserved")
        );
    });

    cases.check("zit_init_leaves_a_database_that_is_not_an_index_untouched", move || {
        let cases = [("junk", b"hello".to_vec()), ("key-refused", vec![b'x'; 4096])];
        let mut failed = Vec::new();
        for (name, bytes) in cases {
            let result = std::panic::catch_unwind(|| {
                let tree = temp_tree(&format!("builder-init-{name}"));
                let repo = tree.root.join("repo");
                let folder = repo.join(DEFAULT_INDEX_DIR);
                let path = database_path(&repo);
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(&path, &bytes).unwrap();
                match name {
                    "junk" => assert!(::store_location::has_foreign_db_file(&repo), "{name}"),
                    "key-refused" => assert!(::store_location::has_key_refused_db_file(&repo), "{name}"),
                    _ => unreachable!(),
                }
                let entries = || {
                    let mut names: Vec<_> =
                        std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
                    names.sort();
                    names
                };
                let before = entries();
                let guard = client(&tree.root.join("state"));
                let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy());
                assert!(
                    matches!(&answer, Err(WatchSyncError::Failed(msg)) if msg.contains(&path.display().to_string())),
                    "{name}: {answer:?}"
                );
                assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}: database bytes changed");
                assert!(!folder.join(".gitignore").exists(), "{name}: .gitignore created");
                assert_eq!(entries(), before, "{name}: directory entries changed");
            });
            if result.is_err() {
                failed.push(name);
            }
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    });

    cases.check("zit_init_rebuilds_a_database_left_without_its_schema", move || {
        let tree = temp_tree("builder-init-schemaless");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let path = database_path(&repo);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"").unwrap();
        assert!(::store_location::has_schemaless_db(&repo));
        let guard = client(&tree.root.join("state"));

        let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap();
        let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
            panic!("expected a completed build: {answer:?}")
        };
        assert!(schemaless_rebuilt);
        assert!(build.success);
        assert_eq!(build.files_indexed, 1);
        assert!(has_file(&repo, "src/a.rs"));
        assert!(::store_location::is_initialized(&repo));
    });
}
