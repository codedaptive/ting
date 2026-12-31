// codechi:test zit
// Fork 4fdda779 languages/dart.ts:689-723: underscore visibility, async on the body, the static keyword.
use super::parse_dart::{first_of_kind, parse};
use super::DartExtractor;
use crate::tree_sitter::MetadataHooks;
use ::shared::Visibility;
use crate::tree_sitter::WalkSource;

#[test]
fn zut_an_underscore_name_is_private_and_any_other_public() {
    // The top-level function comes first: the method's own function_signature would be found before it.
    let source = "void show() {}\nclass A {\n  void _hide() {}\n}\n";
    let tree = parse(source);
    let root = tree.root_node();
    assert_eq!(DartExtractor.visibility_in(first_of_kind(root, "method_signature"), &WalkSource::utf8(source)), Some(Visibility::Private));
    assert_eq!(DartExtractor.visibility_in(first_of_kind(root, "function_signature"), &WalkSource::utf8(source)), Some(Visibility::Public));
}

#[test]
fn zut_a_constructor_wrapper_is_public_whatever_its_name() {
    let source = "class A {\n  factory A._make() => A();\n}\n";
    let tree = parse(source);
    assert_eq!(DartExtractor.visibility_in(first_of_kind(tree.root_node(), "method_signature"), &WalkSource::utf8(source)), Some(Visibility::Public));
}

#[test]
fn zut_async_is_read_from_the_body() {
    let tree = parse("Future<void> a() async {}\nvoid b() {}\n");
    let root = tree.root_node();
    let mut signatures = root.named_children(&mut root.walk()).filter(|n| n.kind() == "function_signature").collect::<Vec<_>>().into_iter();
    assert_eq!(DartExtractor.is_async(signatures.next().unwrap()), Some(true));
    assert_eq!(DartExtractor.is_async(signatures.next().unwrap()), Some(false));
}

#[test]
fn zut_static_is_read_from_the_method_signature() {
    let tree = parse("void f() {}\nclass A {\n  static void s() {}\n}\n");
    let root = tree.root_node();
    assert_eq!(DartExtractor.is_static(first_of_kind(root, "method_signature")), Some(true));
    assert_eq!(DartExtractor.is_static(first_of_kind(root, "function_signature")), Some(false));
}
