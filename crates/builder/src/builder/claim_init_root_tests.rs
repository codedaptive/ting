// codechi:test rit
use super::builder_test_support::{idle_shared, repo, OtherProcess};
use super::claim_init_root::claim_init_root;
use super::init_claim::InitClaim;
use super::ensure_root::ensure_root;
use super::EnsureOutcome;
use crate::JobKind;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use std::collections::HashSet;
use super::builder_test_support::default_key;

mod integration {
    use super::*;

    #[test]
    fn zit_claim_init_root_reserves_only_a_free_root() {
        for (name, already_building, foreign_rebuild) in [
            ("free", false, false),
            ("building", true, false),
            ("foreign-rebuild", false, true),
        ] {
            let root = repo(&format!("claim-init-{name}"));
            let key = root.to_string_lossy().into_owned();
            let (shared, _) = idle_shared(&format!("claim-init-{name}"));
            shared.lock().building.insert(default_key("unrelated"));
            if already_building {
                shared.lock().building.insert(default_key(&key));
            }
            let other = foreign_rebuild.then(OtherProcess::start);
            if let Some(other) = &other {
                other.holds(&root, REBUILD_LOCK_FILE);
            }

            let claim = claim_init_root(&shared, &root, &default_key(&key));
            assert!(match name {
                "free" => matches!(claim, InitClaim::Claimed),
                "building" => matches!(claim, InitClaim::UnderWay),
                "foreign-rebuild" => matches!(claim, InitClaim::RebuildHeld),
                _ => unreachable!(),
            }, "{name}: incorrect claim");
            if name == "free" {
                assert_eq!(ensure_root(&shared, &key, None), EnsureOutcome::Building { root: key.clone() }, "{name}");
            }
            let state = shared.lock();
            let expected = if foreign_rebuild {
                HashSet::from([default_key("unrelated")])
            } else {
                HashSet::from([default_key("unrelated"), default_key(&key)])
            };
            assert_eq!(state.building, expected, "{name}: building ownership");
            let queue = state.queue.state();
            assert!(queue.running.iter().chain(&queue.waiting).all(|job|
                job.root != key || !matches!(job.kind, JobKind::ColdBuild | JobKind::Seed)
            ), "{name}: no build or seed queued");
        }
    }
}
