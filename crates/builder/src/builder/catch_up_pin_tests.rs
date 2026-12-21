// codechi:test zut
use super::builder_test_support::idle_shared;
use super::catch_up_pin::catch_up_pin;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::JobKind;
use ::repo_state::git::temp_dir;

#[test]
fn catch_up_pin_is_absent_without_an_overlay_over_a_settled_base() {
    let base = temp_dir("unbuilt-base");
    for kind in [None, Some(ProjectKind::Index), Some(ProjectKind::Overlay)] {
        let (shared, _) = idle_shared("catch-up-pin");
        let root = temp_dir("pin-root");
        let dir = &shared.options.state_dir;
        if kind.is_some() {
            let opts = RegisterOptions { kind, base: Some(base.display().to_string()), ..Default::default() };
            register_project(dir, &root, &opts).unwrap();
        }
        let mut state = shared.lock();
        state.queue.enqueue(JobKind::CatchUp, root.to_str().unwrap(), None, &[]).unwrap();
        let job = state.queue.lease_next().unwrap();
        assert_eq!(catch_up_pin(dir, &job), None, "{kind:?}");
    }
}
