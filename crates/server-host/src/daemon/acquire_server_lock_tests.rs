// codechi:test rit
use super::server_lock_tests::sample;
use super::{acquire_server_lock, LockAcquire, ServerLock};
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Barrier};

#[test]
fn the_first_taker_holds_the_lock_and_the_next_reads_its_record() {
    let tmp = TempDir::new("acquire");
    let pid_file = tmp.join("server.pid");
    assert_eq!(
        acquire_server_lock(&pid_file, &sample()).unwrap(),
        LockAcquire::Acquired
    );
    let mut other = sample();
    other.pid = 7;
    let text = sample().encode();
    assert_eq!(
        acquire_server_lock(&pid_file, &other).unwrap(),
        LockAcquire::Taken {
            existing: Some(sample()),
            contents: Some(text.clone())
        }
    );
    assert_eq!(std::fs::read_to_string(&pid_file).unwrap(), text);
    // No temp file is left beside the lock.
    assert_eq!(std::fs::read_dir(&tmp.path).unwrap().count(), 1);
}

#[test]
fn racing_takers_elect_exactly_one() {
    let tmp = TempDir::new("acquire-race");
    let pid_file = Arc::new(tmp.join("server.pid"));
    let barrier = Arc::new(Barrier::new(8));
    let takers: Vec<_> = (0..8u32)
        .map(|i| {
            let (pid_file, barrier) = (pid_file.clone(), barrier.clone());
            std::thread::spawn(move || {
                let mut lock = sample();
                lock.pid = 100 + i;
                barrier.wait();
                acquire_server_lock(&pid_file, &lock).unwrap()
            })
        })
        .collect();
    let won = takers
        .into_iter()
        .map(|t| t.join().unwrap())
        .filter(|r| *r == LockAcquire::Acquired)
        .count();
    assert_eq!(won, 1);
    assert!(ServerLock::decode(&std::fs::read_to_string(&*pid_file).unwrap()).is_some());
}

#[test]
fn an_unreadable_record_is_taken_with_no_record() {
    let tmp = TempDir::new("acquire-corrupt");
    let pid_file = tmp.join("server.pid");
    std::fs::write(&pid_file, "garbage").unwrap();
    assert_eq!(
        acquire_server_lock(&pid_file, &sample()).unwrap(),
        LockAcquire::Taken {
            existing: None,
            contents: Some("garbage".into())
        }
    );
}
