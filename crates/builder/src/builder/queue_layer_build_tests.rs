// codechi:test zut
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::builder_test_support::idle_shared;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::queue_layer_build::queue_layer_build;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::JobKind;
use ::repo_state::git::temp_dir;

#[test]
fn queue_layer_build_requests_one_open_unless_stopping() {
    let base = temp_dir("layer-base");
    for (name, jobs, errors) in [("missing", 1, 0), ("waiting", 1, 0), ("stopping", 0, 1)] {
        let (shared, recorded) = idle_shared(name);
        let root = temp_dir(name);
        let key = HoldKey::of(&root, None);
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some(base.display().to_string()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        if name == "waiting" {
            shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
        }
        shared.lock().stopping = name == "stopping";
        assert!(queue_layer_build(&shared, &root, &key), "{name}");
        let waiting = shared.lock().queue.state().waiting;
        assert_eq!(waiting.len(), jobs, "{name}");
        for job in waiting {
            assert_eq!(job.kind, JobKind::Open);
            assert_eq!(job.root, root.display().to_string());
        }
        assert_eq!(recorded.logs.all().len(), errors, "{name}");
    }
}

#[test]
fn queue_layer_build_counts_a_catch_up_or_sync_on_a_live_owned_hold() {
    let base = temp_dir("layer-base");
    for (name, kind, owner, cancelled, failed, opens, owed) in [
        ("catch-up on an owned hold", JobKind::CatchUp, Some(true), false, false, 0, true),
        ("catch-up on an opening owned hold", JobKind::CatchUp, Some(true), false, false, 0, true),
        ("sync on an owned hold", JobKind::Sync, Some(true), false, false, 0, true),
        ("watch sync on an owned hold", JobKind::WatchSync, Some(true), false, false, 0, true),
        ("running catch-up on an owned hold", JobKind::CatchUp, Some(true), false, false, 1, true),
        ("catch-up with no hold", JobKind::CatchUp, None, false, false, 1, false),
        ("catch-up on an unowned hold", JobKind::CatchUp, Some(false), false, false, 1, true),
        ("cancelled catch-up on an owned hold", JobKind::CatchUp, Some(true), true, false, 1, true),
        ("catch-up on an owned hold whose open failed", JobKind::CatchUp, Some(true), false, true, 1, true),
    ] {
        let (shared, _recorded) = idle_shared("catch-up");
        let root = temp_dir("catch-up");
        let key = HoldKey::of(&root, None);
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some(base.display().to_string()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        let mut state = shared.lock();
        if let Some(owner) = owner {
            let mut hold = Hold::opening(1);
            hold.phase = if name == "catch-up on an opening owned hold" { HoldPhase::Opening } else { HoldPhase::Held };
            hold.owner = owner;
            state.holds.insert(key.clone(), hold);
        }
        if failed {
            state.layer_failures.insert(key.clone(), "the open failed".into());
        }
        let paths = if kind == JobKind::WatchSync { vec!["a.rs".to_string()] } else { Vec::new() };
        let id = state.queue.enqueue(kind, &key.root, None, &paths).unwrap();
        if name == "running catch-up on an owned hold" {
            assert_eq!(state.queue.lease_next().unwrap().id, id);
        }
        state.cancellations.insert(id, Arc::new(AtomicBool::new(cancelled)));
        drop(state);
        assert!(queue_layer_build(&shared, &root, &key), "{name}");
        let state = shared.lock();
        let queued_opens = state.queue.state().waiting.iter().filter(|job| job.kind == JobKind::Open).count();
        assert_eq!(queued_opens, opens, "{name}");
        assert_eq!(state.layer_builds_owed.contains(&key), owed, "{name}");
    }
}
