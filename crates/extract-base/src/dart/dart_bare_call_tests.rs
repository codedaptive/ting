// codechi:test zit
// Fork 4fdda779 languages/dart.ts:788-835: the call named at each node kind extractBareCall reads.
use super::dart_bare_call::dart_bare_call;
use super::parse_dart::{all_of_kind, first_of_kind, parse};
use crate::tree_sitter::WalkSource;

fn call_at(source: &str, kind: &str) -> Option<String> {
    let tree = parse(source);
    dart_bare_call(first_of_kind(tree.root_node(), kind), &WalkSource::utf8(source))
}

#[test]
fn zut_a_call_is_named_at_its_argument_selector_only() {
    let source = "void f(box) {\n  box.grow /* by */ (3);\n}\n";
    let tree = parse(source);
    let named: Vec<_> = all_of_kind(tree.root_node(), "selector").into_iter().map(|s| dart_bare_call(s, &WalkSource::utf8(source))).collect();
    assert_eq!(named, [None, Some("box.grow".to_string())]);
}

#[test]
fn zut_a_generic_call_read_as_comparisons_is_named_at_its_lt() {
    let source = "void f(ref) {\n  ref.read<Repo>(repoProvider);\n}\n";
    let tree = parse(source);
    let named: Vec<_> = all_of_kind(tree.root_node(), "relational_operator").into_iter().filter_map(|op| dart_bare_call(op, &WalkSource::utf8(source))).collect();
    assert_eq!(named, ["ref.read"]);
}

#[test]
fn zut_new_and_const_constructors_name_type_and_constructor() {
    assert_eq!(call_at("var w = new MyWidget();\n", "new_expression").as_deref(), Some("MyWidget"));
    assert_eq!(call_at("var e = const EdgeInsets.all(8.0);\n", "const_object_expression").as_deref(), Some("EdgeInsets.all"));
}

#[test]
fn zut_other_nodes_name_no_call() {
    assert_eq!(call_at("void f() {}\n", "function_signature"), None);
}
