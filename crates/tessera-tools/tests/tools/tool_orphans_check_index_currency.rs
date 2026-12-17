// Real files and a real store: integration.
mod integration {
    use ::tool_orphans_freshness::check_index_currency;
    use ::tool_protocol::ProjectHandle;
    use ::shared::test_support::TempDir;
    use ::shared_model::{FileRecord, Language};
    use ::store_location::database_path;
    use ::store_handle::Store;
    use ::graph_data::StoreBatch;
    use ::tool_support_project::IndexedProject;
    use ::tool_support_diff::{ChangeStatus, ChangedFile};
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    /// sha256 of "fn a() {}\n", the hash the indexer stores for that content.
    const FN_A_HASH: &str = "509a0a5b5ce4e59f5039e30a39324342d7a161296bb8eba761983faaeebf6efd";

    fn record(path: &str, content_hash: &str) -> FileRecord {
        FileRecord { path: path.into(), content_hash: content_hash.into(), language: Language::Rust, size: 10, modified_at: 1_000, indexed_at: 1_000, node_count: 0, errors: None, generated: Some(false) }
    }

    fn changed(path: &str, status: ChangeStatus) -> ChangedFile {
        ChangedFile { path: path.into(), status, old_path: None, ranges: vec![], hunks: vec![], ranges_unread: false }
    }

    fn unsynced(root: &TempDir, records: &[FileRecord], files: &[ChangedFile]) -> Vec<String> {
        let writer = Store::open_writer(&database_path(&root.path)).unwrap();
        writer.write_batch(&StoreBatch { nodes: &[], edges: &[], references: &[], files: records }).unwrap();
        writer.close().unwrap();
        let project = IndexedProject::open(&root.path).unwrap();
        check_index_currency(&tool_orphans_store::orphans_store_over(project.graph().store(), reference_data::reference_name_tail), project.sources(), project.root(), files).unwrap()
    }

    fn rit_a_changed_file_hashing_differently_from_its_record_is_listed() {
        let root = TempDir::new("orphans-currency-stale");
        std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
        let got = unsynced(&root, &[record("a.rs", "stale-hash")], &[changed("a.rs", ChangeStatus::Modified)]);
        assert_eq!(got, vec!["a.rs"]);
    }

    fn rit_a_file_matching_its_record_is_not_listed() {
        let root = TempDir::new("orphans-currency-equal");
        std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
        let got = unsynced(&root, &[record("a.rs", FN_A_HASH)], &[changed("a.rs", ChangeStatus::Modified)]);
        assert_eq!(got, Vec::<String>::new());
    }

    fn rit_deleted_outside_unrecorded_and_missing_files_are_skipped() {
        let root = TempDir::new("orphans-currency-skipped");
        for path in ["deleted.rs", "unindexed.rs"] {
            std::fs::write(root.join(path), "fn a() {}\n").unwrap();
        }
        let records = [record("deleted.rs", "stale-hash"), record("../out.rs", "stale-hash"), record("gone.rs", "stale-hash")];
        let files = [
            changed("deleted.rs", ChangeStatus::Deleted),
            changed("../out.rs", ChangeStatus::Modified),
            changed("unindexed.rs", ChangeStatus::Added),
            changed("gone.rs", ChangeStatus::Modified),
        ];
        assert_eq!(unsynced(&root, &records, &files), Vec::<String>::new());
    }

    #[cfg(unix)]
    fn rit_a_symlink_leading_outside_compares_its_target_and_diff_order_is_kept() {
        let root = TempDir::new("orphans-currency-link");
        let outside = TempDir::new("orphans-currency-outside");
        std::fs::write(outside.join("target.rs"), "fn a() {}\n").unwrap();
        symlink(outside.join("target.rs"), root.join("link.rs")).unwrap();
        std::fs::write(root.join("z.rs"), "fn z() {}\n").unwrap();
        std::fs::write(root.join("same.rs"), "fn a() {}\n").unwrap();
        let records = [record("link.rs", "stale-hash"), record("z.rs", "stale-hash"), record("same.rs", FN_A_HASH)];
        let files = [changed("z.rs", ChangeStatus::Modified), changed("same.rs", ChangeStatus::Modified), changed("link.rs", ChangeStatus::Added)];
        assert_eq!(unsynced(&root, &records, &files), vec!["z.rs", "link.rs"]);
    }

    pub(crate) fn cases(cases: &mut crate::Cases) {
        scenarios!(cases;
            rit_a_changed_file_hashing_differently_from_its_record_is_listed,
            rit_a_file_matching_its_record_is_not_listed,
            rit_deleted_outside_unrecorded_and_missing_files_are_skipped,
            #[cfg(unix)]
            rit_a_symlink_leading_outside_compares_its_target_and_diff_order_is_kept,
        );
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    integration::cases(cases);
}
