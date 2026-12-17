// codechi:test rit
//! `extract_enum_members`: enum member names from one member node, the first created returned
//! (f2b04c92 tree-sitter.ts:3043-3076). End-to-end fixtures parse cleanly as their own grammar; the direct cases call
//! the method on Rust syntax shaped like each branch.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::test_context::with_context;
use crate::tree_sitter::test_support::Config;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

fn extract(path: &str, source: &str, native: &Native) -> ExtractionResult {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).expect("grammar");
    assert!(!parser.parse(source, None).expect("tree").root_node().has_error(), "fixture parse: {source}");
    extract_tree_sitter(path, source, native)
}

/// Each enum member's name and column span.
fn members(result: &ExtractionResult) -> Vec<(String, u32, u32)> {
    result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::EnumMember)
        .map(|n| (n.name.clone(), n.start_column, n.end_column))
        .collect()
}

fn swift_enum(source: &str) -> ExtractionResult {
    let mut native = Native::new("swift", Language::Swift);
    native.enums = &["class_declaration"];
    native.members = &["enum_entry"];
    extract("src/E.swift", source, &native)
}

fn member(name: &str, start: u32, end: u32) -> (String, u32, u32) {
    (name.to_string(), start, end)
}

// tree-sitter.ts:3047-3049: a member with one `name` field mints one member spanning the whole member node.
#[test]
fn a_single_name_field_member_spans_its_node() {
    let mut native = Native::new("rust", Language::Rust);
    native.enums = &["enum_item"];
    native.members = &["enum_variant"];
    let result = extract("src/e.rs", "enum E { A(u8), B }", &native);
    assert_eq!(members(&result), [member("A", 9, 14), member("B", 16, 17)]);
}

// tree-sitter.ts:3047-3049: a single Swift case has one `name`, so it spans the whole `case` entry.
#[test]
fn a_single_swift_case_spans_its_entry() {
    assert_eq!(members(&swift_enum("enum E { case put }")), [member("put", 9, 17)]);
}

// tree-sitter.ts:3050-3056: a multi-case Swift entry mints one member per case, each spanning its own name.
#[test]
fn each_case_of_a_multi_case_entry_spans_its_own_name() {
    assert_eq!(
        members(&swift_enum("enum E { case put, delete }")),
        [member("put", 14, 17), member("delete", 19, 25)]
    );
}

// tree-sitter.ts:3071-3073: a childless member node is its own name, beside a name-field member.
#[test]
fn a_childless_member_node_is_its_own_name() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.enums = &["enum_declaration"];
    native.members = &["property_identifier", "enum_assignment"];
    let result = extract("src/e.ts", "enum E { A, B = 2 }", &native);
    assert_eq!(members(&result), [member("A", 9, 10), member("B", 12, 17)]);
}

// tree-sitter.ts:3060-3069: without a name field every identifier child is a member spanning itself, and the first
// created is returned.
#[test]
fn without_a_name_field_each_identifier_child_is_a_member() {
    let (first, names) = with_context("fn f() { g(a, b); }", &Config::default(), |ctx, root| {
        let first = ctx.extract_enum_members(find(root, "arguments").unwrap()).unwrap();
        let names: Vec<(String, NodeKind)> = ctx.result.nodes[1..].iter().map(|n| (n.name.clone(), n.kind)).collect();
        (ctx.result.nodes[first].name.clone(), names)
    });
    assert_eq!(first, "a");
    assert_eq!(names, [("a".to_string(), NodeKind::EnumMember), ("b".to_string(), NodeKind::EnumMember)]);
}

// tree-sitter.ts:3071-3075: a node with named children but no identifier among them mints nothing.
#[test]
fn named_children_without_an_identifier_mint_nothing() {
    let (first, count) = with_context("fn f() { g(1, 2); }", &Config::default(), |ctx, root| {
        (ctx.extract_enum_members(find(root, "arguments").unwrap()), ctx.result.nodes.len())
    });
    assert_eq!((first, count), (None, 1));
}
