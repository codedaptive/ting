// codechi:test rit
//! `emit_re_export_refs` run on a native TypeScript re-export from inside a real extraction (f2b04c92
//! tree-sitter.ts:5011-5039). The hook runs at the file root and returns true, so the walker adds nothing.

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
        ctx.emit_re_export_refs(find(node, "export_statement").expect("export"));
        true
    }
}

fn imports(source: &str) -> Vec<(String, u32, u32)> {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("typescript", Language::Typescript) };
    extract_tree_sitter("src/probe.ts", source, &native)
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (tree-sitter.ts:5022-5037): each specifier links its source-side name, not the alias, where it is written.
#[test]
fn each_specifier_links_its_source_side_name() {
    let found = imports("export { A, B as C } from './y';\n");
    assert_eq!(found, [("A".to_string(), 1, 9), ("B".to_string(), 1, 12)]);
}

// Pinned (tree-sitter.ts:5024): `export * from` names no binding.
#[test]
fn star_re_export_links_nothing() {
    assert_eq!(imports("export * from './y';\n"), Vec::<(String, u32, u32)>::new());
}

// Pinned (tree-sitter.ts:5030): `default` cannot be name-matched.
#[test]
fn default_re_export_links_nothing() {
    assert_eq!(imports("export { default as X } from './y';\n"), Vec::<(String, u32, u32)>::new());
}
