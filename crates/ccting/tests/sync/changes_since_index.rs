// codechi:test rit

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use ::store::Store;
use ::repo_state::changes_since_index_report;
use ::repo_state::count_pending_changes_report;
use ::repo_state::end_freshness_measurements;
use ::index::index_repo;
use ::repo_state::set_default_measurement_timeout;
use ::repo_state::ChangesSinceIndexOptions;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use ::repo_state::{PendingChangeCounts, PendingChangeReport};

use crate::support::{git, temp_tree, write};

pub(crate) static MEASUREMENTS: Mutex<()> = Mutex::new(());

#[test]
fn rit_a_reader_counts_disk_changes_without_updating_the_index_and_returns_unknown_at_the_bound() {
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
        changes_since_index_report(&root, &reader, &options).unwrap(),
        Some(PendingChangeReport { counts: PendingChangeCounts::default(), sparse_unread: false })
    );
    assert_eq!(
        count_pending_changes_report(&root, &reader, &options.scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts::default(), sparse_unread: false }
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
        changes_since_index_report(&root, &reader, &options).unwrap(),
        Some(PendingChangeReport { counts: PendingChangeCounts { added: 1, modified: 1, removed: 1 }, sparse_unread: false })
    );
    assert_eq!(
        count_pending_changes_report(&root, &reader, &options.scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts { added: 1, modified: 1, removed: 1 }, sparse_unread: false }
    );
    let zero = ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        ..Default::default()
    };
    assert_eq!(changes_since_index_report(&root, &reader, &zero).unwrap(), None);
    let start = Instant::now();
    let reads = AtomicU64::new(0);
    let clock = || start + Duration::from_millis(reads.fetch_add(1, Ordering::SeqCst));
    let tiny = ChangesSinceIndexOptions {
        timeout: Duration::from_millis(1),
        clock: &clock,
        ..Default::default()
    };
    assert_eq!(changes_since_index_report(&root, &reader, &tiny).unwrap(), None);
    end_freshness_measurements();
    assert_eq!(
        (
            writer.revision().unwrap(),
            writer.all_files().unwrap(),
            writer.counts().unwrap()
        ),
        before
    );
}

#[test]
fn rit_unstaged_deletion_of_a_git_tracked_file_is_counted_as_removed() {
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
        count_pending_changes_report(&root, &reader, &options.scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 0, removed: 1 }, sparse_unread: false }
    );
}

#[test]
fn rit_the_set_default_bound_reaches_later_default_options_and_earlier_ones_keep_theirs() {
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
        changes_since_index_report(&root, &reader, &ChangesSinceIndexOptions::default()).unwrap(),
        Some(PendingChangeReport { counts: PendingChangeCounts { added: 1, modified: 0, removed: 0 }, sparse_unread: false })
    );

    let early = ChangesSinceIndexOptions::default();
    set_default_measurement_timeout(Duration::ZERO);
    assert_eq!(
        changes_since_index_report(&root, &reader, &ChangesSinceIndexOptions::default()).unwrap(),
        None
    );
    assert_eq!(early.timeout, Duration::from_secs(90));

    set_default_measurement_timeout(Duration::from_millis(8_000));
    end_freshness_measurements();
}
