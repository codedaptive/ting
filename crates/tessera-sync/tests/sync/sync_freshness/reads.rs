use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_first_reads_on_a_current_index_leave_database_files_alone", move || {
        let cases: Vec<_> = ["excluded", "unexcluded", "untracked-notes", "indexed-dirty-source"]
            .into_iter().map(|name| (name, std::thread::spawn(move || {
                let tree = temp_tree(&format!("freshness-first-reads-{name}"));
                let root = tree.root.join("repo");
                repository(&root);
                if name != "excluded" {
                    write(&root, ".git/info/exclude", "");
                }
                if name == "untracked-notes" {
                    write(&root, "notes.txt", "untracked notes\n");
                }
                if name == "indexed-dirty-source" {
                    write(&root, "a.rs", "pub fn edited_before_build() {}\n");
                }
                let vcs = GitVcs::default();
                let db = database_path(&root);
                let opts = IndexOptions { git: Some(&vcs), ..IndexOptions::default() };
                // The data folder as the server makes it, with its own `.gitignore`.
                ::store_location::create_directory(&root).unwrap();
                assert!(build_project_index(&root, &db, &opts, Duration::ZERO, &mut |_| {}, None).unwrap().success, "{name}");
                if name != "excluded" {
                    let status = git(&root, &["status", "--porcelain", "--untracked-files=all"]);
                    assert!(!status.lines().any(|line| line.contains(&format!("{DEFAULT_INDEX_DIR}/"))), "{name}: {status}");
                }
                if name == "indexed-dirty-source" {
                    let status = git(&root, &["status", "--porcelain", "--untracked-files=all"]);
                    // The `git` helper trims its output, so the first line's leading status column may be gone.
                    assert!(status.lines().any(|line| line.trim_start() == "M a.rs"), "{name}: {status}");
                    let reader = Store::open_reader(&db).unwrap();
                    assert!(!reader.nodes_by_name("edited_before_build").unwrap().is_empty(), "{name}: dirty content not indexed");
                    reader.close().unwrap();
                }
                let before = freshness_snapshot(&db);
                assert_eq!(before.0, IndexCompletion::Complete, "{name}");
                assert!(before.3[5].is_some(), "{name}: cold build scope digest");
                let stamp = SearchWriter::open(&db).unwrap().stamped().unwrap();
                let data = root.join(DEFAULT_INDEX_DIR);
                let snapshot = |path: &Path| {
                    let bytes = match std::fs::read(path) {
                        Ok(bytes) => bytes,
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                        Err(error) => panic!("{}: {error}", path.display()),
                    };
                    let mtime = if bytes.is_empty() { None } else { Some(std::fs::metadata(path).unwrap().modified().unwrap()) };
                    (bytes, mtime)
                };
                let db_paths = [data.join(DATABASE_FILENAME), search_sidecar_path(&data.join(DATABASE_FILENAME))];
                let wal_paths = db_paths.each_ref().map(|path| {
                    let mut wal = path.clone().into_os_string();
                    wal.push("-wal");
                    std::path::PathBuf::from(wal)
                });
                let wal_before = wal_paths.each_ref().map(|path| snapshot(path));
                let names = || std::fs::read_dir(&data).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect::<std::collections::BTreeSet<_>>();
                let names_before = names();
                let db_before = db_paths.each_ref().map(|path| snapshot(path));

                let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
                let root_text = root.to_string_lossy().into_owned();
                assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready", "{name}");
                assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true, "{name}");
                assert!(jobs.ended_ok("catch-up", &root_text), "{name}: {:?}", jobs.all());
                for (path, before) in wal_paths.iter().zip(wal_before) {
                    let after = snapshot(path);
                    assert_eq!(after.0.len(), before.0.len(), "{name}: WAL length {}", path.display());
                    assert_eq!(after.0, before.0, "{name}: WAL content {}", path.display());
                    assert_eq!(after.1, before.1, "{name}: WAL mtime {}", path.display());
                }
                // Database files only: `writer.pid` is rewritten by host-lock's `mark_writer_ready` on each catch-up.
                for new in names().difference(&names_before).filter(|new| new.contains(".db")) {
                    // An empty WAL and its index (`-shm`, never zero bytes once open) beside a database already there.
                    let beside = |suffix: &str| new.strip_suffix(suffix).is_some_and(|db| names_before.contains(db));
                    let empty_pair = beside("-shm") || (beside("-wal") && std::fs::metadata(data.join(new)).unwrap().len() == 0);
                    assert!(empty_pair, "{name}: new file {new} in the data folder");
                }
                for (path, before) in db_paths.iter().zip(db_before) {
                    let after = snapshot(path);
                    assert!(after.0 == before.0, "{name}: database bytes {}", path.display());
                    assert_eq!(after.1, before.1, "{name}: database mtime {}", path.display());
                }
                wire.close();
                serving.join().unwrap();
                assert_eq!(freshness_snapshot(&db), before, "{name}: completion, count, revision and metadata");
                assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), stamp, "{name}: sidecar stamp");
                eprintln!("{name}: PASS");
            }))).collect();
        let failed: Vec<_> = cases.into_iter().filter_map(|(name, case)| case.join().err().map(|_| name)).collect();
        assert!(failed.is_empty(), "failed cases: {failed:?}");
    });

    cases.check("zit_a_catch_up_after_a_commit_that_changes_no_file_records_the_head_without_a_job", move || {
        let tree = temp_tree("freshness-catch-up-empty-commit");
        let root = tree.root.join("repo");
        repository(&root);
        let vcs = GitVcs::default();
        let db = database_path(&root);
        let opts = IndexOptions { git: Some(&vcs), ..IndexOptions::default() };
        assert!(build_project_index(&root, &db, &opts, Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let before = freshness_snapshot(&db);
        assert_eq!(before.0, IndexCompletion::Complete);
        git(&root, &["commit", "-q", "--allow-empty", "-m", "empty"]);
        let new_head = git(&root, &["rev-parse", "HEAD"]);

        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root_text = root.to_string_lossy().into_owned();
        assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
        assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
        assert!(jobs.ended_ok("catch-up", &root_text));
        wire.close();
        serving.join().unwrap();

        let after = freshness_snapshot(&db);
        assert_eq!(after.0, IndexCompletion::Complete);
        assert_eq!(after.1, before.1, "write count");
        assert_ne!(after.2, before.2, "revision");
        assert_eq!(after.3[0].as_deref(), Some(new_head.as_str()));
        assert!(after.3[3].as_deref().unwrap_or_default().is_empty());
        assert_eq!(after.3[2], before.3[2], "index state");
        assert_eq!(after.3[4], before.3[4], "module config");
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(::index_git::indexed_dirty_paths(&store, &new_head).unwrap(), Some(Vec::new()));
        store.close().unwrap();
    });

    step_mark_cases(cases);
}
