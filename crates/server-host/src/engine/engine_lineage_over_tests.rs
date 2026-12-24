// codechi:test zut
use super::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use std::path::Path;
use std::sync::Arc;

#[test]
fn zut_checks_the_requested_path_only_when_configured() {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    assert_eq!(engine.lineage_over(Path::new("/work/topic")), None);
    let engine = engine.with_lineage_check(Arc::new(|path| (path == Path::new("/work/topic")).then_some(9)));
    for (path, expected) in [("/work/topic", Some(9)), ("/work", None)] {
        assert_eq!(engine.lineage_over(Path::new(path)), expected, "{path}");
    }
}
