// codechi:test zit
// Fork 4fdda779 languages/dart.ts:792: only a selector holding an argument_part is a call's.
use super::is_dart_call_selector::is_dart_call_selector;
use super::parse_dart::{all_of_kind, first_of_kind, parse};

#[test]
fn zut_the_argument_selector_is_a_call_and_the_accessor_is_not() {
    let tree = parse("void f(a) {\n  a.grow(1);\n}\n");
    let calls: Vec<bool> = all_of_kind(tree.root_node(), "selector").into_iter().map(is_dart_call_selector).collect();
    assert_eq!(calls, [false, true]);
}

#[test]
fn zut_a_node_that_is_no_selector_is_not() {
    let tree = parse("void f(a) {\n  a.grow(1);\n}\n");
    assert!(!is_dart_call_selector(first_of_kind(tree.root_node(), "argument_part")));
}
