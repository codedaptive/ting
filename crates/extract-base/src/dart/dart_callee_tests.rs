// codechi:test zit
// Fork 4fdda779 languages/dart.ts:456-511: the callee of the call whose argument part follows a node.
use super::dart_callee::dart_callee;
use super::is_dart_call_selector::is_dart_call_selector;
use super::parse_dart::{all_of_kind, parse};
use crate::tree_sitter::dart_prev_named;
use crate::tree_sitter::WalkSource;

/// The callee of each call in `source`, from the node its argument part follows, in source order.
fn callees(source: &str) -> Vec<Option<String>> {
    let tree = parse(source);
    all_of_kind(tree.root_node(), "selector")
        .into_iter()
        .filter(|s| is_dart_call_selector(*s))
        .map(|s| dart_callee(dart_prev_named(s).unwrap(), &WalkSource::utf8(source)))
        .collect()
}

fn some(names: &[&str]) -> Vec<Option<String>> {
    names.iter().map(|n| Some(n.to_string())).collect()
}

#[test]
fn zut_plain_and_receiver_calls() {
    assert_eq!(callees("void f(obj) {\n  run();\n  obj.method();\n}\n"), some(&["run", "obj.method"]));
}

#[test]
fn zut_a_chain_off_a_capitalized_call_is_encoded_and_an_instance_chain_is_bare() {
    let found = callees("void f(obj) {\n  Foo.create().bar();\n  obj.foo().bar();\n}\n");
    assert_eq!(found, some(&["Foo.create", "Foo.create().bar", "obj.foo", "bar"]));
}

#[test]
fn zut_a_constructor_through_type_arguments_names_its_type() {
    // The `<…>` selector form of the call (dart.ts:480-483); the constructor_invocation form is dart_bare_call's.
    let source = super::dart_type_arguments_receiver_tests::TYPED_CONSTRUCTOR_CALLS;
    let found = callees(source);
    assert!(found.contains(&Some("BlocProvider.value".to_string())), "{found:?} in {}", parse(source).root_node().to_sexp());
}

#[test]
fn zut_super_and_this_calls_are_their_method() {
    assert_eq!(callees("class A extends B {\n  void f() {\n    super.run();\n  }\n}\n"), some(&["run"]));
}
