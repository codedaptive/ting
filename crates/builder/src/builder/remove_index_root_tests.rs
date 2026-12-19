// codechi:test zit
use super::builder_test_support::{idle_shared, repo};
use super::hold_key::HoldKey;
use super::queue_cold_build::enqueue_cold_build;
use super::remove_index_root::remove_index_root;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::JobKind;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn zit_a_root_whose_build_waits_in_the_queue_is_not_held() {
        let base = repo("remove-queued-base");
        for (name, overlay) in [("remove-queued-cold", false), ("remove-queued-layer", true)] {
            let (shared, _recorded) = idle_shared(name);
            let root = repo(name).canonicalize().unwrap();
            let key = HoldKey::of(&root, None);
            if overlay {
                let opts = RegisterOptions {
                    kind: Some(ProjectKind::Overlay),
                    base: Some(base.to_string_lossy().into_owned()),
                    ..Default::default()
                };
                register_project(&shared.options.state_dir, &root, &opts).unwrap();
                shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
            } else {
                enqueue_cold_build(&mut shared.lock(), &key, true).unwrap();
            }
            let answer = remove_index_root(&shared, &key.root, None);
            assert!(matches!(answer, Err(WatchSyncError::NotHeld(_))), "{name}: {answer:?}");
            assert!(root.join("src/a.rs").exists(), "{name}");
        }
    }
}
