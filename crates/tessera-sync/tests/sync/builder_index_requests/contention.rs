use super::*;

pub(super) fn foreign_remove_cases(cases: &mut crate::Cases) {
    for (name, lock) in [
        ("zit_remove_refuses_foreign_writer", "writer.pid"),
        ("zit_remove_refuses_foreign_rebuild", "rebuild.pid"),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            assert!(build(client, root, true, false).success);
            let folder = repo.join("cg-alt");
            std::fs::write(folder.join("marker"), b"keep").unwrap();
            let foreign = ForeignProcess::start();
            foreign.lock(&folder, lock);
            let snapshot = || {
                let mut entries: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| {
                    let entry = entry.unwrap();
                    (entry.file_name(), std::fs::read(entry.path()).unwrap())
                }).collect();
                entries.sort();
                entries
            };
            let before = snapshot();
            let lock_before = std::fs::read(folder.join(lock)).unwrap();
            let answer = client.remove_index_in(root, ALT);
            if lock == "rebuild.pid" {
                assert_eq!(answer, Err(WatchSyncError::LockUnavailable(::builder_protocol::REBUILD_IN_PROGRESS_MESSAGE.into())));
            } else {
                let holder: ::host_lock::writer::WriterLockInfo = serde_json::from_slice(&lock_before).unwrap();
                let message = ::host_lock::writer::writer_lock_held_message(Some(&holder), &folder.join(lock));
                assert_eq!(answer, Err(WatchSyncError::LockUnavailable(message)));
            }
            assert_eq!(snapshot(), before);
        });
    }
}

pub(super) fn foreign_build_cases(cases: &mut crate::Cases) {
    for (name, init) in [
        ("zit_init_refuses_foreign_rebuild", true),
        ("zit_index_refuses_foreign_rebuild_as_before", false),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            if !init {
                assert!(build(client, root, true, false).success);
            }
            let folder = repo.join("cg-alt");
            std::fs::create_dir_all(&folder).unwrap();
            let foreign = ForeignProcess::start();
            foreign.lock(&folder, "rebuild.pid");
            if init {
                assert_eq!(
                    client.init_in(root, ALT),
                    Err(WatchSyncError::LockUnavailable(::builder_protocol::REBUILD_IN_PROGRESS_MESSAGE.into()))
                );
            } else {
                let root = std::fs::canonicalize(&repo).unwrap();
                assert_eq!(client.index_in(root.to_str().unwrap(), ALT, false),
                    Err(WatchSyncError::LockUnavailable(format!("the index of {} is in use", root.display()))));
            }
            assert!(folder.join("rebuild.pid").is_file());
        });
    }
}
