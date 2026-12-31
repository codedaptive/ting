// codechi:test zit
use super::built_memo::BuiltMemo;
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;

#[test]
fn built_memo_own_layer_built_returns_none_without_a_state_dir() {
    let tmp = TempDir::new("built-memo-own-layer");
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let memo = BuiltMemo::default();
    for case in ["first lookup", "repeated lookup"] {
        assert_eq!(memo.own_layer_built(&engine, &tmp.path, None), None, "{case}");
    }
}
