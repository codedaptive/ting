// codechi:test zit
use super::builder_test_support::{idle_shared, indexed_repo};
use super::catch_up_pin::catch_up_pin;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::JobKind;
use ::repo_state::git::temp_dir;
use ::store::{location::database_path, Store};

#[test]
fn catch_up_pin_is_absent_without_an_overlay_over_a_settled_base() {
    let unbuilt = temp_dir("unbuilt-base");
    let built = indexed_repo("built-base");
    let store = Store::open_writer(&database_path(&built)).unwrap();
    store.set_metadata(::index::INDEXED_AT_COMMIT_KEY, "abc", 1).unwrap();
    let pin = store.content_revision().unwrap();
    store.close().unwrap();
    for (kind, base, expected) in [
        (None, &unbuilt, None),
        (Some(ProjectKind::Index), &unbuilt, None),
        (Some(ProjectKind::Overlay), &unbuilt, None),
        (Some(ProjectKind::Overlay), &built, Some(pin)),
    ] {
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
        assert_eq!(catch_up_pin(dir, &job), expected, "{kind:?}, {}", base.display());
    }
}
