// codechi:test rit
use super::route_handler_at::route_handler_at;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

const FILE: &str = "src/Api.java";

fn spanning(id: &str, kind: NodeKind, name: &str, language: Language, start: u32, end: u32) -> Node {
    let mut n = node(id, kind, name, &format!("Api::{name}"), FILE, language, start);
    n.end_line = end;
    n
}

fn route_ref(name: &str, line: u32, language: Language, kind: EdgeKind) -> ::resolve_base::types::UnresolvedRef {
    uref(&format!("route:{FILE}:{line}:GET:/x"), name, ReferenceKind::Edge(kind), FILE, language, line)
}

// Fork java.ts:741-751; spring-route-handlers.test.ts:171-177: the innermost span holding the line wins.
#[test]
fn zut_innermost_method_or_function_of_the_name_holding_the_line() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(spanning("outer", NodeKind::Function, "h", Language::Java, 1, 30));
    ctx.add_node(spanning("inner", NodeKind::Method, "h", Language::Java, 5, 12));
    ctx.add_node(spanning("class", NodeKind::Class, "h", Language::Java, 6, 9));
    ctx.add_node(spanning("other", NodeKind::Method, "g", Language::Java, 7, 9));
    let found = route_handler_at(&route_ref("h", 8, Language::Java, EdgeKind::References), &ctx);
    assert_eq!(found.map(|n| n.id).as_deref(), Some("inner"));
    let found = route_handler_at(&route_ref("h", 20, Language::Java, EdgeKind::References), &ctx);
    assert_eq!(found.map(|n| n.id).as_deref(), Some("outer"));
}

// Fork java.ts:748: only a strictly later start replaces the pick, so of two equal starts the first indexed stays.
#[test]
fn zut_equal_starts_keep_the_first_indexed() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(spanning("first", NodeKind::Method, "h", Language::Kotlin, 4, 10));
    ctx.add_node(spanning("second", NodeKind::Method, "h", Language::Kotlin, 4, 12));
    let found = route_handler_at(&route_ref("h", 5, Language::Kotlin, EdgeKind::References), &ctx);
    assert_eq!(found.map(|n| n.id).as_deref(), Some("first"));
}

// Fork java.ts:742-743: only a Java or Kotlin `references` ref from a route at its own file and line qualifies.
#[test]
fn zut_other_references_find_no_handler() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(spanning("m", NodeKind::Method, "h", Language::Java, 1, 30));
    assert!(route_handler_at(&route_ref("h", 8, Language::Java, EdgeKind::Calls), &ctx).is_none());
    assert!(route_handler_at(&route_ref("h", 8, Language::Scala, EdgeKind::References), &ctx).is_none());
    let moved = uref(&format!("route:{FILE}:9:GET:/x"), "h", ReferenceKind::Edge(EdgeKind::References), FILE, Language::Java, 8);
    assert!(route_handler_at(&moved, &ctx).is_none());
    let not_route = uref("method:x", "h", ReferenceKind::Edge(EdgeKind::References), FILE, Language::Java, 8);
    assert!(route_handler_at(&not_route, &ctx).is_none());
    assert!(route_handler_at(&route_ref("h", 31, Language::Java, EdgeKind::References), &ctx).is_none());
}
