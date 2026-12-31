// codechi:test rit
use super::enclosing_type::enclosing_type;
use crate::frameworks::test_support::target;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

const FILE: &str = "App/Widget.swift";

fn add(
    ctx: &mut MemoryContext,
    id: &str,
    name: &str,
    kind: NodeKind,
    file: &str,
    lines: (u32, u32),
) {
    let mut node = target(name, kind, file);
    node.id = id.into();
    node.start_line = lines.0;
    node.end_line = lines.1;
    ctx.add_node(node);
}

fn found(
    file: &str,
    start: u32,
    end: u32,
    name: Option<&str>,
    ctx: &MemoryContext,
) -> Option<String> {
    enclosing_type(file, start, end, name, ctx).map(|node| node.id)
}

#[test]
fn zut_innermost_of_two_nested_types_wins() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "outer", "Outer", NodeKind::Struct, FILE, (1, 20));
    add(&mut ctx, "inner", "Inner", NodeKind::Class, FILE, (5, 10));
    assert_eq!(found(FILE, 6, 7, None, &ctx), Some("inner".into()));
    assert_eq!(found(FILE, 12, 13, None, &ctx), Some("outer".into()));
}

#[test]
fn zut_no_type_spanning_the_lines_is_none() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "widget", "Widget", NodeKind::Enum, FILE, (5, 10));
    assert_eq!(found(FILE, 4, 6, None, &ctx), None);
    assert_eq!(found(FILE, 9, 11, None, &ctx), None);
}

#[test]
fn zut_non_type_kinds_are_ignored() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "function", "helper", NodeKind::Function, FILE, (1, 20));
    add(&mut ctx, "method", "show", NodeKind::Method, FILE, (2, 19));
    assert_eq!(found(FILE, 5, 6, None, &ctx), None);
    add(&mut ctx, "protocol", "Shown", NodeKind::Protocol, FILE, (1, 20));
    assert_eq!(found(FILE, 5, 6, None, &ctx), Some("protocol".into()));
}

#[test]
fn zut_named_lookup_matches_only_that_type_name() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "outer", "Outer", NodeKind::Struct, FILE, (1, 20));
    add(&mut ctx, "inner", "Inner", NodeKind::Class, FILE, (5, 10));
    assert_eq!(found(FILE, 6, 7, Some("Outer"), &ctx), Some("outer".into()));
    assert_eq!(found(FILE, 6, 7, Some("Missing"), &ctx), None);
}

#[test]
fn zut_only_nodes_in_the_given_file_count() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "elsewhere", "Widget", NodeKind::Class, "App/Other.swift", (1, 20));
    assert_eq!(found(FILE, 5, 6, None, &ctx), None);
    assert_eq!(found("App/Other.swift", 5, 6, None, &ctx), Some("elsewhere".into()));
}
