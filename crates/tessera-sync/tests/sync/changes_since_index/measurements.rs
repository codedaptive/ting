use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_unstaged_deletion_of_a_git_tracked_file_is_counted_as_removed", move || {
        let tree = temp_tree("changes-since-index-unstaged-deletion");
        let root = tree.root.join("repo");
        write(&root, "gone.rs", "pub fn gone() {}\n");
        write(&root, "keep.rs", "pub fn keep() {}\n");
        write(&root, "other.rs", "pub fn other() {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "init"]);
        let db = tree.root.join("index.db");
        let writer = Store::open_writer(&db).unwrap();
        let build = IndexOptions {
            threads: 2,
            indexed_at: Some(1),
            ..IndexOptions::default()
        };
        let result = index_repo(&root, &writer, &build, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        let reader = Store::open_reader(&db).unwrap();
        std::fs::remove_file(root.join("gone.rs")).unwrap();
        let options = ChangesSinceIndexOptions::default();
        assert_eq!(
            count_changes_since_index(&source_files::DiskSource, &root, &reader, &options.scan).unwrap(),
            PendingChangeCounts { added: 0, modified: 0, removed: 1 }
        );
    });

    cases.check("rit_the_set_default_bound_reaches_later_default_options_and_earlier_ones_keep_theirs", move || {
        let _measurements = MEASUREMENTS.lock().unwrap_or_else(PoisonError::into_inner);
        let tree = temp_tree("changes-since-index-default-bound");
        let root = tree.root.join("repo");
        write(&root, "keep.rs", "pub fn keep() {}\n");
        git(&root, &["init", "-q"]);
        let db = tree.root.join("index.db");
        let writer = Store::open_writer(&db).unwrap();
        let build = IndexOptions {
            threads: 2,
            indexed_at: Some(1),
            ..IndexOptions::default()
        };
        let result = index_repo(&root, &writer, &build, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        let reader = Store::open_reader(&db).unwrap();
        write(&root, "new.rs", "pub fn added() {}\n");
        end_freshness_measurements();

        set_default_measurement_timeout(Duration::from_secs(90));
        assert_eq!(ChangesSinceIndexOptions::default().timeout, Duration::from_secs(90));
        assert_eq!(
            changes_since_index(&root, reader.path(), &ChangesSinceIndexOptions::default()).unwrap(),
            Some(PendingChangeCounts {
                added: 1,
                modified: 0,
                removed: 0
            })
        );

        let early = ChangesSinceIndexOptions::default();
        set_default_measurement_timeout(Duration::ZERO);
        assert_eq!(
            changes_since_index(&root, reader.path(), &ChangesSinceIndexOptions::default()).unwrap(),
            None
        );
        assert_eq!(early.timeout, Duration::from_secs(90));

        set_default_measurement_timeout(Duration::from_millis(8_000));
        end_freshness_measurements();
    });
}
