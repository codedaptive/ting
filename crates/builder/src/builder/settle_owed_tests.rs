// codechi:test zit
use super::builder_test_support::{default_key, idle_shared};
use super::settle_owed::settle_owed;
use crate::JobKind;

#[test]
fn owed_work_settles_when_only_an_open_of_another_key_waits() {
    for (root, folder) in [("/other", None), ("/r", Some("other"))] {
        let (shared, _) = idle_shared("settle-owed");
        let mut state = shared.lock();
        let key = default_key("/r");
        state.layer_builds_owed.insert(key.clone());
        state.queue.enqueue(JobKind::Open, root, folder, &[]).unwrap();
        settle_owed(&mut state, &key);
        assert!(!state.layer_builds_owed.contains(&key), "{root} {folder:?}");
    }
}
