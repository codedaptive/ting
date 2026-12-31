// codechi:test rit
use super::ts_head_supertypes::ts_head_supertypes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn supertypes(kind: NodeKind, source: &str) -> Option<Vec<String>> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", source);
    ts_head_supertypes(&node("a", kind, "A", "A", "a.ts", Language::Typescript, 1), &ctx)
}

fn names(written: &[&str]) -> Option<Vec<String>> {
    Some(written.iter().map(|w| w.to_string()).collect())
}

// Fork name-matcher.ts:30527-30538: the `extends` part, then each `implements` part, in order.
#[test] fn zut_head_extends_then_implements() {
    assert_eq!(supertypes(NodeKind::Class, "class A extends B implements C, D {\n}\n"), names(&["B", "C", "D"]));
}
// Fork :30530-30531: an interface's `extends` clause names several, split at commas and trimmed.
#[test] fn zut_head_interface_extends_several() {
    assert_eq!(supertypes(NodeKind::Interface, "interface A extends B, C {\n}\n"), names(&["B", "C"]));
}
// Fork :30532-30533: an `extends` part that is not a name, as a mixin call, makes the whole head null.
#[test] fn zut_head_mixin_extends_is_none() {
    assert_eq!(supertypes(NodeKind::Class, "class A extends Mixin(Base) {\n}\n"), None);
}
// Fork :30532-30534: an `implements` part that is not a name (`C[]`) is skipped, the rest kept.
#[test] fn zut_head_non_name_implements_part_is_skipped() {
    assert_eq!(supertypes(NodeKind::Class, "class A extends B implements C[], D {\n}\n"), names(&["B", "D"]));
}
// Fork :30528: keywords match at word boundaries, so `extendsable` and `implementsX` are names, not clause ends.
#[test] fn zut_head_keyword_inside_a_name_does_not_split() {
    assert_eq!(
        supertypes(NodeKind::Class, "class A extends extendsable implements implementsX {\n}\n"),
        names(&["extendsable", "implementsX"]),
    );
}
// Fork :30532: a dotted name is a name, kept as written.
#[test] fn zut_head_dotted_name_is_kept() {
    assert_eq!(supertypes(NodeKind::Class, "class A extends ns.Base {\n}\n"), names(&["ns.Base"]));
}
// Fork :30526,30529,30539: a head with neither keyword names nothing, an empty list.
#[test] fn zut_head_without_supertypes_is_empty() {
    assert_eq!(supertypes(NodeKind::Class, "class A {\n}\n"), names(&[]));
}
