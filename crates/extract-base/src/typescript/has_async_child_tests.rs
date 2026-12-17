// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:278-284: an `async` keyword child.
use super::has_async_child::has_async_child;
use super::parse_tsjs::{first_of_kind, parse};

#[test]
fn async_functions_and_methods() {
    let tree = parse("typescript", "async function f() {}");
    assert!(has_async_child(first_of_kind(tree.root_node(), "function_declaration")));
    let tree = parse("javascript", "class A { async m() {} }");
    assert!(has_async_child(first_of_kind(tree.root_node(), "method_definition")));
}

#[test]
fn plain_function_is_not_async() {
    let tree = parse("typescript", "function f() { async(); }");
    assert!(!has_async_child(first_of_kind(tree.root_node(), "function_declaration")));
}
