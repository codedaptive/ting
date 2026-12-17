// codechi:test rit
//! `extract_inline_imports` through native extractions with no import hook (f2b04c92 tree-sitter.ts:4841-4948).

use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::members_types::native_fixture::Native;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn extract(grammar: &'static str, language: Language, imports: &'static [&'static str], source: &str) -> ExtractionResult {
    let native = Native { imports, calls: &[], ..Native::bound(grammar, language) };
    extract_tree_sitter("src/probe.x", source, &native)
}

/// Each import node as (name, signature).
fn import_nodes(result: &ExtractionResult) -> Vec<(&str, &str)> {
    result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Import)
        .map(|n| (n.name.as_str(), n.signature.as_deref().unwrap_or("")))
        .collect()
}

fn imported(result: &ExtractionResult) -> Vec<(&str, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

// Pinned (tree-sitter.ts:4844-4881): `import os, a.b as s` makes one node per module, signed with the statement, and
// links each module where its dotted name is written.
#[test]
fn python_import_makes_one_node_per_module() {
    let statement = "import os, app.signals as s";
    let result = extract("python", Language::Python, &["import_statement"], &format!("{statement}\n"));
    assert_eq!(import_nodes(&result), [("os", statement), ("app.signals", statement)]);
    assert_eq!(imported(&result), [("os", 1, 7), ("app.signals", 1, 11)]);
}

// Pinned (tree-sitter.ts:4883-4920): each Go spec is a node signed with its own text and linked at the spec.
#[test]
fn go_grouped_import_makes_one_node_per_spec() {
    let source = "package p\nimport (\n\t\"fmt\"\n\tlog \"github.com/x/log\"\n)\n";
    let result = extract("go", Language::Go, &["import_declaration"], source);
    assert_eq!(import_nodes(&result), [("fmt", "\"fmt\""), ("github.com/x/log", "log \"github.com/x/log\"")]);
    assert_eq!(imported(&result), [("fmt", 3, 1), ("github.com/x/log", 4, 1)]);
}

// Pinned (tree-sitter.ts:4912-4917): a single Go import is one spec.
#[test]
fn go_single_import_is_one_spec() {
    let result = extract("go", Language::Go, &["import_declaration"], "package p\nimport \"os\"\n");
    assert_eq!(import_nodes(&result), [("os", "\"os\"")]);
}

// Pinned (tree-sitter.ts:4922-4945, pushPhpUseRef 5162-5172): a PHP group makes `Prefix\Name` nodes, each linked by
// its stored `Prefix::Name`.
#[test]
fn php_group_use_makes_one_node_per_clause() {
    let statement = "use Foo\\{A, B};";
    let result = extract("php", Language::Php, &["namespace_use_declaration"], &format!("<?php\n{statement}\n"));
    assert_eq!(import_nodes(&result), [("Foo\\A", statement), ("Foo\\B", statement)]);
    assert_eq!(imported(&result), [("Foo::A", 2, 0), ("Foo::B", 2, 0)]);
}

// Pinned (tree-sitter.ts:4922-4926, 4949-4954): an ungrouped PHP use is no inline shape, so the statement itself is
// the fallback node.
#[test]
fn ungrouped_php_use_falls_back_to_the_statement() {
    let statement = "use Foo\\Bar;";
    let result = extract("php", Language::Php, &["namespace_use_declaration"], &format!("<?php\n{statement}\n"));
    assert_eq!(import_nodes(&result), [(statement, statement)]);
}
