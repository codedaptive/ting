// codechi:test rit
use std::sync::Arc;

use super::hold::Hold;
use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use ::repo_state::git::temp_dir;
use crate::BuilderQueue;
use crate::JobKind;
use crate::SystemClock;
use super::builder_test_support::default_key;

#[test]
fn the_cold_builds_a_previous_builder_left_count_as_building() {
    let dir = temp_dir("service-state-left");
    {
        let mut queue = BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap();
        queue.enqueue(JobKind::ColdBuild, "/built", None, &[]).unwrap();
        queue.enqueue(JobKind::ColdBuild, "/built", Some("cg-alt"), &[]).unwrap();
        queue.enqueue(JobKind::Sync, "/synced", None, &[]).unwrap();
    }
    let state = ServiceState::new(BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap());
    let mut building: Vec<_> = state.building.iter().cloned().collect();
    building.sort();
    assert_eq!(building, [default_key("/built"), HoldKey { root: "/built".into(), folder: Some("cg-alt".into()) }]);
    assert!(state.plain_cold_builds.is_empty(), "a left cold build is re-checked as not plain");
}

#[test]
fn a_hold_is_live_only_for_its_own_generation_while_open_and_owned() {
    let dir = temp_dir("service-state-live");
    let mut state = ServiceState::new(BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap());
    let mut hold = Hold::opening(3);
    state.holds.insert(default_key("/r"), Hold::opening(3));
    assert!(!state.is_live(&default_key("/r"), 3), "not this process's to write yet");
    hold.owner = true;
    state.holds.insert(default_key("/r"), hold);
    assert!(state.is_live(&default_key("/r"), 3));
    assert!(!state.is_live(&default_key("/r"), 4) && state.hold_mut(&default_key("/r"), 4).is_none(), "another hold of the root");
    state.stopping = true;
    assert!(!state.is_live(&default_key("/r"), 3), "a stopping service takes no writes");
    state.stopping = false;
    state.hold_mut(&default_key("/r"), 3).unwrap().closed = true;
    assert!(!state.is_live(&default_key("/r"), 3));
    let alt = HoldKey { root: "/r".into(), folder: Some("cg-alt".into()) };
    state.holds.insert(alt.clone(), Hold { owner: true, ..Hold::opening(3) });
    assert!(state.is_live(&alt, 3), "one root's holds in two folders are two holds");
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_seed_a_previous_builder_left_waiting_counts_as_building() {
        let dir = temp_dir("service-state-left-seed");
        {
            let mut queue = BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap();
            queue.enqueue_with_also_roots(JobKind::Seed, "/seeded", None, &[], &["/source".to_string()]).unwrap();
        }
        let state = ServiceState::new(BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap());
        assert_eq!(state.building.iter().collect::<Vec<_>>(), [&default_key("/seeded")]);
    }
}
