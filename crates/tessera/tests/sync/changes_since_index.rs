// codechi:test rit
//! A status probe of a cold-built index after disk changes, through the public read-only surface.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ::store::Store;
use ::repo_state::changes_since_index;
use ::repo_state::count_changes_since_index;
use ::repo_state::end_freshness_measurements;
use ::index::index_repo;
use ::repo_state::set_default_measurement_timeout;
use ::repo_state::ChangesSinceIndexOptions;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use ::repo_state::PendingChangeCounts;

use crate::support::{git, temp_tree, write};

/// Both tests end the process's freshness measurements, which would stop the other's measurement in flight.
static MEASUREMENTS: Mutex<()> = Mutex::new(());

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
        changes_since_index(&root, &reader, &options).unwrap(),
        Some(PendingChangeCounts::default())
    );
    assert_eq!(
        count_changes_since_index(&root, &reader, &options.scan).unwrap(),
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
        changes_since_index(&root, &reader, &options).unwrap(),
        Some(PendingChangeCounts {
            added: 1,
            modified: 1,
            removed: 1
        })
    );
    assert_eq!(
        count_changes_since_index(&root, &reader, &options.scan).unwrap(),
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
    assert_eq!(changes_since_index(&root, &reader, &zero).unwrap(), None);
    let start = Instant::now();
    let reads = AtomicU64::new(0);
    let clock = || start + Duration::from_millis(reads.fetch_add(1, Ordering::SeqCst));
    let tiny = ChangesSinceIndexOptions {
        timeout: Duration::from_millis(1),
        clock: &clock,
        ..Default::default()
    };
    assert_eq!(changes_since_index(&root, &reader, &tiny).unwrap(), None);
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
fn rit_a_joined_read_keeps_its_own_deadline_while_the_longer_measurement_finishes() {
    let _measurements = MEASUREMENTS.lock().unwrap_or_else(PoisonError::into_inner);
    end_freshness_measurements();
    let tree = temp_tree("changes-since-index-joined-deadline");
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
    write(&root, "new.rs", "pub fn added() {}\n");

    let (published_send, published_receive) = mpsc::channel();
    let (gate_send, gate_receive) = mpsc::channel::<()>();
    let (owner_send, owner_receive) = mpsc::channel();
    let owner_root = root.clone();
    let owner_db = db.clone();
    let owner = std::thread::spawn(move || {
        let reader = Store::open_reader(&owner_db).unwrap();
        let gate_receive = Mutex::new(gate_receive);
        let calls = AtomicU64::new(0);
        let clock = || {
            if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                let _ = published_send.send(());
                let _ = gate_receive.lock().unwrap_or_else(PoisonError::into_inner).recv();
            }
            Instant::now()
        };
        let options = ChangesSinceIndexOptions {
            timeout: Duration::from_secs(90),
            clock: &clock,
            ..Default::default()
        };
        let result = changes_since_index(&owner_root, &reader, &options).map_err(|e| e.to_string());
        let _ = owner_send.send(result);
    });
    if let Err(error) = published_receive.recv_timeout(Duration::from_secs(60)) {
        drop(gate_send);
        let _ = owner.join();
        end_freshness_measurements();
        panic!("the owner did not publish its measurement: {error}");
    }

    let (joiner_send, joiner_receive) = mpsc::channel();
    let joiner = std::thread::spawn(move || {
        let reader = Store::open_reader(&db).unwrap();
        let start = Instant::now();
        let calls = AtomicU64::new(0);
        let clock = || start + Duration::from_secs(calls.fetch_add(1, Ordering::SeqCst));
        let options = ChangesSinceIndexOptions {
            timeout: Duration::from_secs(2),
            clock: &clock,
            ..Default::default()
        };
        let result = changes_since_index(&root, &reader, &options).map_err(|e| e.to_string());
        let _ = joiner_send.send(result);
    });
    let joined_answer = joiner_receive.recv_timeout(Duration::from_secs(60));
    drop(gate_send);
    let owner_thread = owner.join();
    let joiner_thread = joiner.join();
    let owner_answer = owner_receive.recv_timeout(Duration::from_secs(60));
    end_freshness_measurements();

    assert!(
        joined_answer.is_ok(),
        "a joined read must answer by its own deadline while the longer measurement is held"
    );
    assert_eq!(joined_answer.unwrap().unwrap(), None);
    owner_thread.unwrap();
    joiner_thread.unwrap();
    assert_eq!(
        owner_answer.unwrap().unwrap(),
        Some(PendingChangeCounts { added: 1, modified: 0, removed: 0 })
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
        count_changes_since_index(&root, &reader, &options.scan).unwrap(),
        PendingChangeCounts { added: 0, modified: 0, removed: 1 }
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
        changes_since_index(&root, &reader, &ChangesSinceIndexOptions::default()).unwrap(),
        Some(PendingChangeCounts {
            added: 1,
            modified: 0,
            removed: 0
        })
    );

    let early = ChangesSinceIndexOptions::default();
    set_default_measurement_timeout(Duration::ZERO);
    assert_eq!(
        changes_since_index(&root, &reader, &ChangesSinceIndexOptions::default()).unwrap(),
        None
    );
    assert_eq!(early.timeout, Duration::from_secs(90));

    set_default_measurement_timeout(Duration::from_millis(8_000));
    end_freshness_measurements();
}
