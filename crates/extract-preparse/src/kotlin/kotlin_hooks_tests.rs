// codechi:test rit
//! Fork kotlin.ts:260-265, 344-363, 462-576 at 4fdda779, Kotlin extractor hooks.

use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};
use super::KotlinExtractor;
use ::extract_base::tree_sitter::{extract_tree_sitter, LanguageHooks};
use ::shared::NodeKind;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_pre_parse_blanks_the_fun_of_a_fun_interface() {
    assert_eq!(KotlinExtractor.pre_parse("fun interface X {}\n", "X.kt"), "    interface X {}\n");
    assert_eq!(KotlinExtractor.pre_parse("fun f() {}\n", "f.kt"), "fun f() {}\n");
}

#[test]
fn zut_class_declarations_classify_by_keyword() {
    let source = "interface I\nenum class E { A }\ndata class D(val a: Int)\n";
    let tree = parse_kotlin(source);
    let kinds: Vec<NodeKind> = nodes_of_kind(tree.root_node(), "class_declaration")
        .into_iter()
        .map(|c| KotlinExtractor.classify_class(c))
        .collect();
    assert_eq!(kinds, [NodeKind::Interface, NodeKind::Enum, NodeKind::Class]);
}

#[test]
fn zut_package_is_the_dotted_identifier() {
    let source = "package com.example.foo\n";
    let tree = parse_kotlin(source);
    let header = nodes_of_kind(tree.root_node(), "package_header")[0];
    assert_eq!(KotlinExtractor.extract_package(header, &WalkSource::utf8(source)).as_deref(), Some("com.example.foo"));
}

#[test]
fn zut_body_and_receiver_hooks_read_the_declaration() {
    let source = "fun Foo.bar() { baz() }\n";
    let tree = parse_kotlin(source);
    let function = nodes_of_kind(tree.root_node(), "function_declaration")[0];
    assert_eq!(KotlinExtractor.resolve_body(function, "function_body").map(|b| b.kind()), Some("function_body"));
    assert_eq!(KotlinExtractor.receiver_type(function, &WalkSource::utf8(source)).as_deref(), Some("Foo"));
}

/// Runs the whole walker, so it is an integration test.
mod integration {
    use super::*;

    #[test]
    fn zit_own_line_accessor_calls_are_not_also_given_to_the_class() {
        let source = "class C {\n    val n: Int\n        get() = compute()\n    fun compute(): Int = 1\n}\n";
        let result = extract_tree_sitter("C.kt", source, &KotlinExtractor);
        let owners: Vec<&str> = result.unresolved_references.iter()
            .filter(|r| r.reference_name == "compute")
            .map(|r| result.nodes.iter().find(|n| n.id == r.from_node_id).unwrap().name.as_str())
            .collect();
        assert_eq!(owners, ["n"]);
    }
}
