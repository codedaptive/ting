// codechi:test zit
use super::queue_open_build;
use crate::engine::engine_ensure_start_tests::Probe;
use crate::engine::engine_registered_overlay_open_tests::overlay;
use ::shared::test_repo::TempDir;

#[test]
fn zit_queue_open_build_only_for_registered_folders() {
    for (case, registered, state_present, builder_present) in [
        ("unregistered", false, true, true),
        ("no state", true, false, true),
        ("no builder", true, true, false),
    ] {
        let temp = TempDir::new(case);
        let root = temp.path.canonicalize().unwrap().join("root");
        std::fs::create_dir_all(&root).unwrap();
        let state = temp.path.join("state");
        if registered {
            overlay(&state, &root, &temp.path.join("base"), None, None);
        }
        let mut probe = Probe::new(state_present.then_some(state));
        if !builder_present {
            std::sync::Arc::get_mut(&mut probe.engine).unwrap().builder = None;
        }
        let launch = root.clone();
        probe.prompt(move |engine| queue_open_build(engine, &launch));
        probe.idle();
    }
}
