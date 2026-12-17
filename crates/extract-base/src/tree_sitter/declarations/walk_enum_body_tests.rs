// codechi:test rit
//! `walk_enum_body`: an enum body under the enum's scope, members split by name and everything else visited
//! (f2b04c92 tree-sitter.ts:3011-3037). Java fixtures parse cleanly as Java.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

fn java_enum(source: &str) -> ExtractionResult {
    let mut native = Native::new("java", Language::Java);
    native.enums = &["enum_declaration"];
    native.members = &["enum_constant"];
    native.methods = &["method_declaration"];
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).expect("grammar");
    assert!(!parser.parse(source, None).expect("tree").root_node().has_error(), "fixture parse: {source}");
    extract_tree_sitter("src/E.java", source, &native)
}

fn named<'a>(result: &'a ExtractionResult, name: &str) -> Vec<(NodeKind, &'a str)> {
    result.nodes.iter().filter(|n| n.name == name).map(|n| (n.kind, n.qualified_name.as_str())).collect()
}

// tree-sitter.ts:3016-3020: each member node mints its members under the enum.
#[test]
fn members_are_minted_under_the_enum() {
    let result = java_enum("enum E { A, B }");
    assert_eq!(
        (named(&result, "A"), named(&result, "B")),
        (vec![(NodeKind::EnumMember, "E::A")], vec![(NodeKind::EnumMember, "E::B")])
    );
}

// tree-sitter.ts:3031-3033: a child that is no member type is visited under the enum, so its method is the enum's.
#[test]
fn a_non_member_child_is_visited_under_the_enum() {
    let result = java_enum("enum E { A; int f() { return 1; } }");
    assert_eq!(named(&result, "f"), [(NodeKind::Method, "E::f")]);
}

// tree-sitter.ts:3019-3029, 2272-2273: a constant's own class body declares its members under the constant.
#[test]
fn a_constant_body_declares_its_members_under_the_constant() {
    let result = java_enum("enum E { PLUS { int apply() { return 1; } } }");
    assert_eq!(named(&result, "apply"), [(NodeKind::Method, "E::PLUS::apply")]);
}

// tree-sitter.ts:3024-3029: the constant leaves the scope after its body, so the next member is the enum's again.
#[test]
fn the_constant_scope_closes_after_its_body() {
    let result = java_enum("enum E { PLUS { int apply() { return 1; } }, MINUS }");
    assert_eq!(named(&result, "MINUS"), [(NodeKind::EnumMember, "E::MINUS")]);
}
