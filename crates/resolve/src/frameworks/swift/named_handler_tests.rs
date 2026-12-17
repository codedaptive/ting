// codechi:test rit
use super::named_handler::named_handler;
use crate::frameworks::test_support::target;
use ::resolve_base::context::MemoryContext;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, qualified_name: &str) -> Node {
    let mut node = target("show", NodeKind::Method, "App/Widget.swift");
    node.id = id.into();
    node.qualified_name = qualified_name.into();
    node.start_line = 3;
    node.end_line = 3;
    node
}

#[test]
fn zut_exact_owner_precedes_nested_owner() {
    let ctx = MemoryContext::default();
    let nodes = [
        method("nested", "Outer::Widget::show"),
        method("exact", "Widget::show"),
    ];
    assert_eq!(named_handler("Widget", "show", &nodes, &ctx), Some("exact".into()));
}

#[test]
fn zut_unrelated_owner_does_not_match() {
    let ctx = MemoryContext::default();
    let nodes = [method("other", "Other::show")];
    assert_eq!(named_handler("Widget", "show", &nodes, &ctx), None);
}

#[test]
fn zut_nested_full_owner_matches_without_exact_owner() {
    let ctx = MemoryContext::default();
    let nodes = [method("nested", "Outer::A::Widget::show")];
    assert_eq!(named_handler("A.Widget", "show", &nodes, &ctx), Some("nested".into()));
}

fn extension_context(declaration: &str, owner_name: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Widget.swift", &format!("{declaration}\n Widget {{\n func show() {{}}\n}}"));
    let mut owner = target(owner_name, NodeKind::Class, "App/Widget.swift");
    owner.end_line = 4;
    ctx.add_node(owner);
    ctx
}

#[test]
fn zut_dotted_extension_matches_declaration() {
    let ctx = extension_context("extension A .", "Widget");
    let nodes = [method("handler", "Widget::show")];
    assert_eq!(named_handler("A.Widget", "show", &nodes, &ctx), Some("handler".into()));
}

#[test]
fn zut_dotted_extension_rejects_other_declaration() {
    let ctx = extension_context("extension C .", "Widget");
    let nodes = [method("handler", "Widget::show")];
    assert_eq!(named_handler("A.Widget", "show", &nodes, &ctx), None);
}

#[test]
fn zut_dotted_extension_requires_enclosing_tail_type() {
    let ctx = extension_context("extension A .", "Other");
    let nodes = [method("handler", "Widget::show")];
    assert_eq!(named_handler("A.Widget", "show", &nodes, &ctx), None);
}

#[test]
fn zut_dotted_path_does_not_use_nested_tail_fallback() {
    let ctx = extension_context("extension A .", "Widget");
    let nodes = [method("handler", "Other::Widget::show")];
    assert_eq!(named_handler("A.Widget", "show", &nodes, &ctx), None);
}
