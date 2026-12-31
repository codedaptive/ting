// codechi:test rit
use super::ts_own_method::ts_own_method;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn class() -> ::shared::Node {
    let mut cls = node("class", NodeKind::Class, "Service", "Service", "a.ts", Language::Typescript, 1);
    cls.end_line = 10;
    cls
}

// Fork name-matcher.ts:30600-30604 finds the class's own method.
#[test]
fn zut_own_method_found() {
    let mut ctx = MemoryContext::default();
    let mut method = node("method", NodeKind::Method, "register", "Service::register", "a.ts", Language::Typescript, 2);
    method.end_line = 3;
    ctx.add_node(method);
    assert_eq!(ts_own_method(&class(), "register", &ctx).map(|n| n.id).as_deref(), Some("method"));
}
// Fork :30600-30604 requires the owner, not only its span.
#[test]
fn zut_nested_other_owner_is_not_own_method() {
    let mut ctx = MemoryContext::default();
    let mut method = node("nested", NodeKind::Method, "register", "Service::Nested::register", "a.ts", Language::Typescript, 3);
    method.end_line = 4;
    ctx.add_node(method);
    assert!(ts_own_method(&class(), "register", &ctx).is_none());
}
// Fork :30600-30604 accepts methods, not properties.
#[test]
fn zut_property_is_not_a_method() {
    let mut ctx = MemoryContext::default();
    let mut property = node("property", NodeKind::Property, "register", "Service::register", "a.ts", Language::Typescript, 2);
    property.end_line = 2;
    ctx.add_node(property);
    assert!(ts_own_method(&class(), "register", &ctx).is_none());
}
// Fork :30600-30604 requires a member inside the class span.
#[test]
fn zut_method_outside_class_span_is_not_own() {
    let mut ctx = MemoryContext::default();
    let mut method = node("outside", NodeKind::Method, "register", "Service::register", "a.ts", Language::Typescript, 11);
    method.end_line = 12;
    ctx.add_node(method);
    assert!(ts_own_method(&class(), "register", &ctx).is_none());
}
