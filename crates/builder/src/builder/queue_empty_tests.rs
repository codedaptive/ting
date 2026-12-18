// codechi:test zit
use super::builder_test_support::{default_key, idle_shared};
use super::queue_empty::queue_empty;
use crate::{JobKind, MAINTENANCE_ROOT};

mod integration {
    use super::*;

    #[test]
    fn zit_queue_empty_counts_jobs_and_init_claims() {
        for (name, expected) in [
            ("running", false),
            ("waiting", false),
            ("unclaimed", false),
            ("init", false),
            ("maintenance", false),
            ("none", true),
        ] {
            let (shared, _recorded) = idle_shared(&format!("queue-empty-{name}"));
            let mut state = shared.lock();
            match name {
                "running" | "waiting" => {
                    state.queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
                    if name == "running" {
                        state.queue.lease(crate::Runner::Second).unwrap();
                    }
                }
                "unclaimed" => {
                    state.queue.fail_submit_at = Some(state.queue.submits + 1);
                    assert!(state.queue.enqueue(JobKind::Open, "/a", None, &[]).is_err());
                }
                "init" => {
                    state.building.insert(default_key("/a"));
                }
                "maintenance" => {
                    state.queue.enqueue(JobKind::MaintainCleanUp, MAINTENANCE_ROOT, None, &[]).unwrap();
                }
                "none" => {}
                _ => unreachable!(),
            }
            drop(state);
            assert_eq!(queue_empty(&shared), expected, "{name}");
        }
    }
}
