// codechi:test zit
use super::objc_resolve_body::objc_resolve_body;
use super::test_support::with_first;

// objc.ts resolveBody: a method definition has no body field, so its compound statement is its body.
#[test]
fn zut_a_method_body_is_its_compound_statement() {
    let source = "@implementation W\n- (void)run { go(); }\n@end\n";
    let body = with_first(source, "method_definition", |n| objc_resolve_body(n, "body").map(|b| &source[b.byte_range()]));
    assert_eq!(body, Some("{ go(); }"));
}

// objc.ts resolveBody: the body field comes first.
#[test]
fn zut_the_body_field_is_preferred() {
    let source = "void f(void) { a(); }\n";
    let body = with_first(source, "function_definition", |n| objc_resolve_body(n, "body").map(|b| &source[b.byte_range()]));
    assert_eq!(body, Some("{ a(); }"));
}

// objc.ts resolveBody: a node with neither has no body.
#[test]
fn zut_a_node_without_a_body_has_none() {
    let source = "int x;\n";
    assert!(with_first(source, "declaration", |n| objc_resolve_body(n, "body").is_none()));
}
