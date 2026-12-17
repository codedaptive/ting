// codechi:test rit
use super::ts_type_declared_in::ts_type_declared_in;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:30512-30515: the first class or interface of the name in the file, past other kinds and
// other files.
#[test]
fn zut_first_class_or_interface_in_the_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("elsewhere", NodeKind::Class, "Service", "Service", "b.ts", Language::Typescript, 1));
    ctx.add_node(node("const", NodeKind::Constant, "Service", "Service", "a.ts", Language::Typescript, 1));
    ctx.add_node(node("iface", NodeKind::Interface, "Service", "Service", "a.ts", Language::Typescript, 3));
    ctx.add_node(node("cls", NodeKind::Class, "Service", "Service", "a.ts", Language::Typescript, 9));
    assert_eq!(ts_type_declared_in("a.ts", "Service", &ctx).map(|n| n.id).as_deref(), Some("iface"));
}
// Fork :30514: a type alias or component of the name is not a member owner.
#[test]
fn zut_other_kinds_are_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("alias", NodeKind::TypeAlias, "Service", "Service", "a.ts", Language::Typescript, 1));
    ctx.add_node(node("component", NodeKind::Component, "Service", "Service", "a.ts", Language::Typescript, 3));
    assert_eq!(ts_type_declared_in("a.ts", "Service", &ctx), None);
}
