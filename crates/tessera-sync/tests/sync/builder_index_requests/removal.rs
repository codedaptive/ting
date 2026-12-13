use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_remove_index_under_a_held_root_releases_it_and_removes_the_index", move || {
        let tree = temp_tree("builder-remove-index");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        index(&repo);
        let root = repo.to_string_lossy().into_owned();
        let guard = client(&tree.root.join("state"));
        let client = guard.client.as_ref().unwrap();
        hold(client, &root);
        let pid = client.pid().unwrap();
        assert_eq!(writer_pid(&repo), Some(pid));

        assert!(client.remove_index(&root).unwrap());
        assert!(!repo.join(DEFAULT_INDEX_DIR).exists());
        assert_ne!(writer_pid(&repo), Some(pid));
        assert!(matches!(client.sync_result(&root), Err(WatchSyncError::NotHeld(_))));
    });

    released_cases(cases);

    held_during_build_cases(cases);

    foreign_remove_cases(cases);

    foreign_build_cases(cases);

    #[cfg(unix)]
    error_log_cases(cases);

    #[cfg(unix)]
    quiet_cases(cases);
}
