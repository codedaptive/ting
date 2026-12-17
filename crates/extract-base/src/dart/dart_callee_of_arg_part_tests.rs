// codechi:test zit
// Fork 4fdda779 languages/dart.ts:430-454: the callee of the call an argument-part selector closes.
use super::dart_callee_of_arg_part::dart_callee_of_arg_part;
use super::is_dart_call_selector::is_dart_call_selector;
use super::parse_dart::{all_of_kind, parse};
use crate::tree_sitter::WalkSource;

/// The callee of each call in `source`, in source order.
fn callees(source: &str) -> Vec<Option<String>> {
    let tree = parse(source);
    all_of_kind(tree.root_node(), "selector")
        .into_iter()
        .filter(|s| is_dart_call_selector(*s))
        .map(|s| dart_callee_of_arg_part(s, &WalkSource::utf8(source)))
        .collect()
}

#[test]
fn zut_a_receiver_call_and_a_chained_call() {
    let found = callees("void f() {\n  Foo.create().bar();\n}\n");
    assert_eq!(found, [Some("Foo.create".to_string()), Some("bar".to_string())]);
}

#[test]
fn zut_a_bare_call_is_its_name() {
    assert_eq!(callees("void f() {\n  run(1);\n}\n"), [Some("run".to_string())]);
}
