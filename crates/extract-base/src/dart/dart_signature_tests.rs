// codechi:test zit
// Fork 4fdda779 languages/dart.ts:667-688: return type, a space, then the parameter list, as written.
use super::dart_signature::dart_signature;
use super::parse_dart::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

fn signature_of(source: &str, kind: &str) -> Option<String> {
    let tree = parse(source);
    dart_signature(first_of_kind(tree.root_node(), kind), &WalkSource::utf8(source))
}

#[test]
fn zut_a_function_has_return_type_and_parameters() {
    assert_eq!(signature_of("Report load(String id) => r;\n", "function_signature").as_deref(), Some("Report (String id)"));
}

#[test]
fn zut_a_void_method_has_void_and_parameters() {
    assert_eq!(signature_of("class A {\n  void run(int n) {}\n}\n", "method_signature").as_deref(), Some("void (int n)"));
}

#[test]
fn zut_a_redirecting_factory_has_only_parameters() {
    let source = "class Foo {\n  const factory Foo.loading() = _Loading;\n}\n";
    assert_eq!(signature_of(source, "redirecting_factory_constructor_signature").as_deref(), Some("()"));
}
