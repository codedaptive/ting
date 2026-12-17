// codechi:test zit
//! Fork kotlin.ts:439-461 at 4fdda779, resolveBody.

use super::kotlin_resolve_body::kotlin_resolve_body;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};

#[test]
fn zut_bodies_are_found_by_type() {
    let source = "fun f() { g() }\nclass K { fun m() {} }\nenum class E { A, B }\ninterface I { fun abstractOne() }\n";
    let tree = parse_kotlin(source);
    let root = tree.root_node();
    let functions = nodes_of_kind(root, "function_declaration");
    let classes = nodes_of_kind(root, "class_declaration");
    let kind = |node| kotlin_resolve_body(node).map(|b| b.kind());
    assert_eq!(kind(functions[0]), Some("function_body"));
    assert_eq!(kind(classes[0]), Some("class_body"));
    assert_eq!(kind(classes[1]), Some("enum_class_body"));
    assert_eq!(kind(functions[2]), None);
}

/// A one-line nested `fun interface`, as written, misparses into a `function_declaration` whose body is a
/// `{`-led ERROR child.
#[test]
fn zut_a_brace_led_error_child_is_the_body() {
    let source = "class A {\n  fun interface F { fun x() }\n  fun a() {}\n}\n";
    let tree = parse_kotlin(source);
    let misparsed = nodes_of_kind(tree.root_node(), "function_declaration")
        .into_iter()
        .find(|f| f.named_children(&mut f.walk()).any(|c| c.kind() == "ERROR"))
        .unwrap();
    let body = kotlin_resolve_body(misparsed).unwrap();
    assert_eq!((body.kind(), body.child(0).map(|c| c.kind())), ("ERROR", Some("{")));
}
