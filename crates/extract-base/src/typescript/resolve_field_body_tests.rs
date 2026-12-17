// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:213-241, javascript.ts:33-60: the function value's body field.
use super::parse_tsjs::{first_of_kind, parse};
use super::resolve_field_body::resolve_field_body;

fn body_text(grammar: &str, kind: &str, source: &str) -> Option<String> {
    let tree = parse(grammar, source);
    resolve_field_body(first_of_kind(tree.root_node(), kind), "body").map(|body| source[body.byte_range()].to_string())
}

#[test]
fn ts_field_bodies() {
    let field = "public_field_definition";
    assert_eq!(body_text("typescript", field, "class A { f = (e) => { go(e); }; }").as_deref(), Some("{ go(e); }"));
    assert_eq!(body_text("typescript", field, "class A { f = withBatchedUpdates((e) => { go(e); }); }").as_deref(), Some("{ go(e); }"));
    assert_eq!(body_text("typescript", field, "class A { f = 1; }"), None);
}

#[test]
fn js_field_bodies() {
    assert_eq!(body_text("javascript", "field_definition", "class A { f = function() { go(); }; }").as_deref(), Some("{ go(); }"));
    assert_eq!(body_text("javascript", "field_definition", "class A { f = throttle((e) => e); }").as_deref(), Some("e"));
}

#[test]
fn other_nodes_have_no_resolved_body() {
    assert_eq!(body_text("typescript", "method_definition", "class A { m() { go(); } }"), None);
}
