// codechi:test rit
//! `emit_rust_use_binding_refs` run on a native Rust `use` from inside a real extraction (f2b04c92
//! tree-sitter.ts:5041-5105). The hook runs at the file root and returns true, so the walker adds nothing.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

struct Probe;
impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        ctx.emit_rust_use_binding_refs(find(node, "use_declaration").expect("use"));
        true
    }
}

fn imports(source: &str) -> Vec<(String, u32, u32)> {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("rust", Language::Rust) };
    extract_tree_sitter("src/probe.rs", source, &native)
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (tree-sitter.ts:5054-5058, 5091-5103): a path links whole, at the path.
#[test]
fn use_path_links_its_full_path() {
    assert_eq!(imports("pub use self::sub::Item;\n"), [("self::sub::Item".to_string(), 1, 8)]);
}

// Pinned (tree-sitter.ts:5064-5083, 5095): a group's path prefixes each item, an alias links its source path, and
// `self` binds no leaf.
#[test]
fn group_items_link_under_the_group_path() {
    let found = imports("use crate::m::{A, B as C, self};\n");
    assert_eq!(found, [("crate::m::A".to_string(), 1, 15), ("crate::m::B".to_string(), 1, 18)]);
}

// Pinned (tree-sitter.ts:5064-5078): nested groups join every enclosing path.
#[test]
fn nested_groups_join_their_paths() {
    let names: Vec<String> = imports("use a::{b::{C, D}, E};\n").into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(names, ["a::b::C", "a::b::D", "a::E"]);
}

// Pinned (tree-sitter.ts:5049, 5095): a wildcard binds no leaf.
#[test]
fn wildcard_links_nothing() {
    assert_eq!(imports("use foo::bar::*;\n"), Vec::<(String, u32, u32)>::new());
}
