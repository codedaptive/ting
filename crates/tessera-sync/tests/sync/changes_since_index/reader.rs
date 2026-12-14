use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_reader_counts_disk_changes_without_updating_the_index_and_returns_unknown_at_the_bound", move || {
        let _measurements = MEASUREMENTS.lock().unwrap_or_else(PoisonError::into_inner);
        let tree = temp_tree("changes-since-index");
        let root = tree.root.join("repo");
        write(&root, "changed.rs", "pub fn before() {}\n");
        write(&root, "gone.rs", "pub fn gone() {}\n");
        write(&root, "keep.rs", "pub fn keep() {}\n");
        write(&root, ".gitignore", "ignored/\n");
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
        let before = (
            writer.revision().unwrap(),
            writer.all_files().unwrap(),
            writer.counts().unwrap(),
        );
        // Give successful fixture counts explicit finite completion headroom; the zero/tiny options below
        // separately exercise deadline behavior.
        let options = ChangesSinceIndexOptions {
            timeout: Duration::from_secs(90),
            ..Default::default()
        };
        end_freshness_measurements();
        assert_eq!(
            changes_since_index(&root, reader.path(), &options).unwrap(),
            Some(PendingChangeCounts::default())
        );
        assert_eq!(
            count_changes_since_index(&source_files::DiskSource, &root, &reader, &options.scan).unwrap(),
            PendingChangeCounts::default()
        );

        write(
            &root,
            "changed.rs",
            "pub fn after() {}\npub fn another() {}\n",
        );
        write(&root, "new.rs", "pub fn added() {}\n");
        write(&root, "ignored/not_pending.rs", "pub fn ignored() {}\n");
        write(
            &root,
            "node_modules/not_pending.rs",
            "pub fn dependency() {}\n",
        );
        std::fs::remove_file(root.join("gone.rs")).unwrap();
        assert_eq!(
            changes_since_index(&root, reader.path(), &options).unwrap(),
            Some(PendingChangeCounts {
                added: 1,
                modified: 1,
                removed: 1
            })
        );
        assert_eq!(
            count_changes_since_index(&source_files::DiskSource, &root, &reader, &options.scan).unwrap(),
            PendingChangeCounts {
                added: 1,
                modified: 1,
                removed: 1
            }
        );
        let zero = ChangesSinceIndexOptions {
            timeout: Duration::ZERO,
            ..Default::default()
        };
        assert_eq!(changes_since_index(&root, reader.path(), &zero).unwrap(), None);
        let start = Instant::now();
        let reads = AtomicU64::new(0);
        let clock = || start + Duration::from_millis(reads.fetch_add(1, Ordering::SeqCst));
        let tiny = ChangesSinceIndexOptions {
            timeout: Duration::from_millis(1),
            clock: &clock,
            ..Default::default()
        };
        assert_eq!(changes_since_index(&root, reader.path(), &tiny).unwrap(), None);
        end_freshness_measurements();
        assert_eq!(
            (
                writer.revision().unwrap(),
                writer.all_files().unwrap(),
                writer.counts().unwrap()
            ),
            before
        );
    });
}
