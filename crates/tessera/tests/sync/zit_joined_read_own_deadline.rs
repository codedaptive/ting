// codechi:test zit

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::{changes_since_index, end_freshness_measurements, ChangesSinceIndexOptions, PendingChangeCounts};
use ::store::Store;

use crate::support::{git, temp_tree, write};

#[test]
fn zit_a_joined_read_keeps_its_own_deadline_while_the_longer_measurement_finishes() {
    let _measurements = crate::changes_since_index::MEASUREMENTS.lock().unwrap_or_else(PoisonError::into_inner);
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
