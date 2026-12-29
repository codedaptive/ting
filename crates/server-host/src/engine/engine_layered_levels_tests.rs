// codechi:test zut
use super::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[test]
fn layered_levels_uses_the_configured_hook_for_the_requested_path() {
    let seen = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
    let recorded = seen.clone();
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
        .with_layered_levels(Arc::new(move |path: &Path| {
            recorded.lock().unwrap().push(path.to_path_buf());
            7
        }));
    let path = Path::new("/work/topic");
    assert_eq!(engine.layered_levels(path), 7);
    assert_eq!(*seen.lock().unwrap(), vec![path.to_path_buf()]);
}
