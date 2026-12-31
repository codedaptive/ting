// codechi:test rit
use super::test_support::*;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn a_reference_is_positioned_in_utf16_columns_and_carries_its_kind_and_origin() {
    let result = run("main.tf", "/*\u{e9}*/ module \"m\" {\n  source = \"./m\"\n}\n");
    let r = reference(&result, "module.m:file");
    assert_eq!((r.line, r.column), (1, 6));
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Imports));
    assert_eq!(r.from_node_id, qualified(&result, "module.m").id);
    assert_eq!((r.file_path.as_deref(), r.language), (None, None));
}
