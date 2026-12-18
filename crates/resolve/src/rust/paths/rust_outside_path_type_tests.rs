// codechi:test rit
use super::rust_outside_path_type;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn outside_aliases_keep_the_original_name_and_project_roots_are_not_outside() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("call", ReferenceKind::Edge(EdgeKind::Calls), 7, 4);
    assert_eq!(
        rust_outside_path_type("Display", &[], &r, cx).as_deref(),
        Some("Display")
    );
    assert_eq!(
        rust_outside_path_type("PathBuf", &["std".into(), "path".into()], &r, cx).as_deref(),
        Some("PathBuf")
    );
    assert!(rust_outside_path_type("Thing", &["crate".into()], &r, cx).is_none());
}
