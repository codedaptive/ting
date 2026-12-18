// codechi:test zit
use super::queue_open_build;
use crate::engine::engine_ensure_start_tests::Probe;
use crate::engine::engine_registered_overlay_open_tests::overlay;
use ::builder::registry::{layer_path, ProjectKind, ProjectLayer};
use ::shared::test_repo::TempDir;

#[test]
fn zit_queue_open_build_only_for_registered_folders() {
    for (case, kind, state_present, builder_present, expected) in [
        ("overlay", Some(ProjectKind::Overlay), true, true, true),
        ("index", Some(ProjectKind::Index), true, true, true),
        ("unregistered", None, true, true, false),
        ("no state", Some(ProjectKind::Overlay), false, true, false),
        ("no builder", Some(ProjectKind::Overlay), true, false, false),
    ] {
        let temp = TempDir::new(case);
        let root = temp.path.canonicalize().unwrap().join("root");
        std::fs::create_dir_all(&root).unwrap();
        let state = temp.path.join("state");
        if let Some(kind) = kind {
            if kind == ProjectKind::Overlay {
                overlay(&state, &root, &temp.path.join("base"), None, None);
            } else {
                let record = ProjectLayer {
                    root: root.display().to_string(),
                    kind,
                    base: String::new(),
                };
                let path = layer_path(&state, &record.root);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, serde_json::to_vec(&record).unwrap()).unwrap();
            }
        }
        let mut probe = Probe::new(state_present.then_some(state));
        if !builder_present {
            std::sync::Arc::get_mut(&mut probe.engine).unwrap().builder = None;
        }
        let launch = root.clone();
        probe.prompt(move |engine| queue_open_build(engine, &launch));
        if expected {
            probe.expect(&root, &root, None);
        } else {
            probe.idle();
        }
    }
}
