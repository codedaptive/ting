// codechi:test zut
use super::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[test]
fn zut_vcs_root_answers_the_configured_check() {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
        .with_vcs_root(Arc::new(|path| (path == Path::new("/r/src")).then(|| PathBuf::from("/r"))));
    for (path, expected) in [("/r/src", Some(PathBuf::from("/r"))), ("/elsewhere", None)] {
        assert_eq!(engine.vcs_root(Path::new(path)), expected, "{path}");
    }
}
