// codechi:test zut
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, UNIX_EPOCH};

use super::schema_memo::memoized;

#[test]
fn a_blocked_inspection_leaves_other_paths_free_and_only_matching_keys_hit() {
    let a = PathBuf::from("/schema-memo-unit/a/ccting.db");
    let b = PathBuf::from("/schema-memo-unit/b/ccting.db");
    let key = ((UNIX_EPOCH, 4096), None);
    let (entered, started) = channel();
    let (release, wait) = channel();
    let (answer, result) = channel();
    thread::scope(|scope| {
        let path = &a;
        let blocked = scope.spawn(move || {
            memoized(path, key, || {
                entered.send(()).unwrap();
                wait.recv().unwrap();
                true
            })
        });
        started.recv().unwrap();
        scope.spawn(move || answer.send(memoized(&b, key, || false)).unwrap());
        let independent = result.recv_timeout(Duration::from_secs(30));
        release.send(()).unwrap();
        assert_eq!(independent, Ok(false));
        assert!(blocked.join().unwrap());
    });
    assert!(memoized(&a, key, || panic!("unexpected inspection")));
    let mut inspected = false;
    assert!(!memoized(&a, (key.0, Some((UNIX_EPOCH, 32))), || {
        inspected = true;
        false
    }));
    assert!(inspected);
}
