// codechi:test zit
use super::builder_test_support::{default_key, idle_shared};
use super::settle_owed::settle_owed;
use crate::JobKind;

#[test]
fn owed_work_is_kept_only_for_a_waiting_open_of_the_same_key() {
    for (root, folder, expected) in [
        (None, None, false),
        (Some("/r"), None, true),
        (Some("/other"), None, false),
        (Some("/r"), Some("other"), false),
    ] {
        let (shared, _) = idle_shared("settle-owed");
        let mut state = shared.lock();
        let key = default_key("/r");
        state.layer_builds_owed.insert(key.clone());
        if let Some(root) = root {
            state.queue.enqueue(JobKind::Open, root, folder, &[]).unwrap();
        }
        settle_owed(&mut state, &key);
        assert_eq!(state.layer_builds_owed.contains(&key), expected, "{root:?} {folder:?}");
    }
}
