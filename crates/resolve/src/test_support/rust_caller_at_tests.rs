// codechi:test zit
use super::RustCaller;
use ::shared::EdgeKind;
use ::shared::Language;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_fixture_reference_keeps_its_requested_kind_and_position() {
    let p = RustCaller::new();
    let r = p.at("other", EdgeKind::Calls.into(), 14, 25);
    assert_eq!((r.line, r.column, r.language), (14, 25, Language::Rust));
    assert_eq!(r.from_node_id, p.node("src/caller.rs", 6).id);
    assert_eq!(r.reference_name, "other");
    assert_eq!(r.reference_kind, EdgeKind::Calls.into());
}
