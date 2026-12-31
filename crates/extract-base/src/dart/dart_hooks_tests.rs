// codechi:test zit
// Fork 4fdda779 languages/dart.ts:617-646, 724-750: the declaration wrapper, body and naming hooks.
use super::parse_dart::{first_of_kind, parse};
use super::DartExtractor;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkSource;

#[test]
fn zut_a_signature_opening_its_declaration_is_wrapped_by_it() {
    // An abstract method is `declaration > function_signature`.
    let tree = parse("abstract class R {\n  void load();\n}\n");
    let signature = first_of_kind(tree.root_node(), "function_signature");
    assert_eq!(DartExtractor.declaration_wrapper(signature).map(|w| w.kind()), Some("declaration"));
}

#[test]
fn zut_a_signature_with_a_body_has_no_wrapper() {
    let tree = parse("void f() {}\n");
    assert!(DartExtractor.declaration_wrapper(first_of_kind(tree.root_node(), "function_signature")).is_none());
}

#[test]
fn zut_a_function_body_is_the_next_sibling_and_a_bodiless_one_has_none() {
    let tree = parse("void f() {}\nabstract class R {\n  void load();\n}\n");
    let signatures = super::parse_dart::all_of_kind(tree.root_node(), "function_signature");
    assert_eq!(DartExtractor.resolve_body(signatures[0], "body").map(|b| b.kind()), Some("function_body"));
    let bodiless = signatures[1];
    assert!(DartExtractor.resolve_body(bodiless, "body").is_none());
}

#[test]
fn zut_an_extension_body_is_found_without_a_body_field() {
    let tree = parse("extension E on String {\n  void f() {}\n}\n");
    let extension = first_of_kind(tree.root_node(), "extension_declaration");
    assert_eq!(DartExtractor.resolve_body(extension, "body").map(|b| b.kind()), Some("extension_body"));
}

// Fork 4fdda779 languages/dart.ts:652-666: the unnamed constructor is skipped, a named one kept, an orphan const
// constructor skipped, a method misparsed as a constructor kept.
#[test]
fn zut_only_unnamed_and_orphan_constructors_are_misparsed_functions() {
    let source = "class Foo {\n  Foo(this.x);\n  Foo.named();\n}\nclass Action {\n  reduce(this.x);\n}\n";
    let tree = parse(source);
    let verdicts: Vec<bool> = super::parse_dart::all_of_kind(tree.root_node(), "constructor_signature")
        .into_iter()
        .map(|c| DartExtractor.misparsed_function("", c, &WalkSource::utf8(source)))
        .collect();
    assert_eq!(verdicts, [true, false, false]);
}

#[test]
fn zut_names_follow_the_fork() {
    let source = "typedef Report Maker(int n);\nclass A = B with C;\nclass Foo {\n  factory Foo.create() => Foo();\n  Foo(this.x);\n}\n";
    let tree = parse(source);
    let root = tree.root_node();
    let name = |kind| DartExtractor.resolve_name(first_of_kind(root, kind), &WalkSource::utf8(source));
    assert_eq!(name("type_alias").as_deref(), Some("Maker"));
    assert_eq!(name("class_definition").as_deref(), Some("A"));
    assert_eq!(name("method_signature").as_deref(), Some("create"));
    // The unnamed constructor falls through to the default name, its class.
    assert_eq!(name("constructor_signature"), None);
}
