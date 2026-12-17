// codechi:test zit
//! Fork kotlin.ts:367-373, 449-455 at 4fdda779, the `{`-led ERROR body test.

use super::is_error_class_body::is_error_class_body;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};

#[test]
fn zut_an_error_led_by_a_brace_is_a_class_body() {
    let tree = parse_kotlin("class A { { ) fun a() {} }\n");
    let error = nodes_of_kind(tree.root_node(), "ERROR")[0];
    assert!(is_error_class_body(error));
}

#[test]
fn zut_an_error_led_by_another_token_and_a_real_class_body_are_not() {
    let tree = parse_kotlin("class A { ) }\n");
    let root = tree.root_node();
    assert!(!is_error_class_body(nodes_of_kind(root, "ERROR")[0]));
    assert!(!is_error_class_body(nodes_of_kind(root, "class_body")[0]));
}
