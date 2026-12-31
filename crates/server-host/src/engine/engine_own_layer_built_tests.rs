// codechi:test zit
use super::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;

#[test]
fn zit_own_layer_built_answers_only_for_own_layer_folders() {
    for (case, with_state) in [("no state dir", false), ("a plain folder outside git", true)] {
        let tmp = TempDir::new("own-layer-built");
        let root = tmp.join("plain");
        std::fs::create_dir(&root).unwrap();
        let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
        engine.state_dir = with_state.then(|| tmp.join("state"));
        assert_eq!(engine.own_layer_built(&root, None), None, "{case}");
    }
}
