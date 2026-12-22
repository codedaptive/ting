// codechi:test zit
use std::sync::atomic::AtomicBool;

use super::builder_test_support::{default_key, idle_shared};
use super::prior_build::prior_build;
use crate::JobKind;

#[test]
fn prior_build_answers_before_waiting() {
    let cancelled = AtomicBool::new(true);
    for (name, building, cancel, seed, expected) in [
        ("not-building", false, None, false, false),
        ("cancelled", true, Some(&cancelled), false, true),
        ("seed-waiting", true, None, true, true),
    ] {
        let (shared, _) = idle_shared(&format!("prior-build-{name}"));
        let key = default_key("root");
        if building {
            shared.lock().building.insert(key.clone());
        }
        if seed {
            shared.lock().queue.enqueue(JobKind::Seed, &key.root, None, &[]).unwrap();
        }
        assert_eq!(prior_build(&shared, &key, cancel), expected, "{name}");
    }
}
