// codechi:test zit
use super::builder_test_support::idle_shared;
use super::hold_key::HoldKey;
use super::QueuePlace::{Queued, Running};
use crate::queue::{Lane, Runner};
use crate::JobKind::{CatchUp, ColdBuild, Open, Seed, Sync, WatchSync};

#[test]
fn sync_place_prefers_running_then_counts_waiters_on_the_same_builder() {
    let key = HoldKey { root: "/one".into(), folder: None };
    let sync = (Sync, "/one", None);
    let catch = (CatchUp, "/one", None);
    let watch = (WatchSync, "/one", None);
    let other = (Sync, "/two", None);
    let cold = (ColdBuild, "/elsewhere", None);
    for (name, running, waiting, expected) in [
        ("sync", Some(sync), vec![], Some(Running)),
        ("catch", Some(catch), vec![], Some(Running)),
        ("watch", Some(watch), vec![], Some(Running)),
        ("both", Some(watch), vec![sync], Some(Running)),
        (
            "first",
            Some((Open, "/three", None)),
            vec![cold, other, catch, watch],
            Some(Queued { jobs_ahead: 1, cold_builds_ahead: 0 }),
        ),
        ("cold", None, vec![(ColdBuild, "/one", None)], None),
        ("seed", Some((Seed, "/one", None)), vec![], None),
        ("open", None, vec![(Open, "/one", None)], None),
        ("folder", Some((Sync, "/one", Some("alt"))), vec![], None),
        ("root", None, vec![other], None),
        ("empty", None, vec![], None),
    ] {
        let (shared, _recorded) = idle_shared(&format!("sync-place-{name}"));
        {
            let mut state = shared.lock();
            if let Some((kind, root, folder)) = running {
                state.queue.enqueue(kind, root, folder, &[]).unwrap();
                state.queue.lease_next().unwrap();
            }
            for (kind, root, folder) in waiting {
                let id = state.queue.enqueue(kind, root, folder, &[]).unwrap();
                let repo = if root == "/elsewhere" { root } else { "/repo" };
                let runner = Runner { repo: repo.into(), lane: Lane::Base };
                state.queue.record_runners(vec![(id, root.into(), runner, None)]);
            }
        }
        assert_eq!(shared.status_view().sync_place(&key, &shared.options.state_dir), expected, "{name}");
    }
}
