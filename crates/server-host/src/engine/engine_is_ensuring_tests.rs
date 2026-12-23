// codechi:test zit
use super::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use std::path::Path;

#[test]
fn zit_is_ensuring() {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let root = Path::new("layer");
    assert!(!engine.is_ensuring(root, Some("data")));
    engine.ensures_started.lock().unwrap().insert((root.into(), Some("data".into())));
    for (path, folder, expected) in [
        (root, Some("data"), true),
        (root, Some("other"), false),
        (Path::new("other"), Some("data"), false),
    ] {
        assert_eq!(engine.is_ensuring(path, folder), expected, "{path:?} {folder:?}");
    }
}
