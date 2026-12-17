// codechi:test rit
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn zut_innermost_type_at_reference_wins() {
    let mut outer = node("outer", NodeKind::Class, "Outer", "Outer", "a.dart", Language::Dart, 1);
    outer.end_line = 30;
    let inner = node("inner", NodeKind::Class, "Inner", "Inner", "a.dart", Language::Dart, 5);
    let ctx = context_of(vec![outer, inner]);
    let r = uref("f", "x", EdgeKind::Calls.into(), "a.dart", Language::Dart, 7);
    assert_eq!(super::dart_enclosing_type(&r, &ctx).map(|n| n.id), Some("inner".into()));
}
