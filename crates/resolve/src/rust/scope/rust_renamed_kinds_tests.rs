// codechi:test rit
use super::rust_renamed_kinds::rust_renamed_kinds;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn each_reference_kind_admits_its_targets() {
    let calls = rust_renamed_kinds(ReferenceKind::Edge(EdgeKind::Calls)).expect("calls");
    assert!(calls(NodeKind::Function) && calls(NodeKind::EnumMember) && !calls(NodeKind::Trait));
    let value = rust_renamed_kinds(ReferenceKind::FunctionRef).expect("function_ref");
    assert!(value(NodeKind::Function) && !value(NodeKind::Struct));
    let refs = rust_renamed_kinds(ReferenceKind::Edge(EdgeKind::References)).expect("references");
    assert!(refs(NodeKind::Trait) && refs(NodeKind::EnumMember) && !refs(NodeKind::Method));
    assert!(rust_renamed_kinds(ReferenceKind::Edge(EdgeKind::Imports)).is_none());
}
