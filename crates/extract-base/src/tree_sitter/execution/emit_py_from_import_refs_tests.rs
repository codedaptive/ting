// codechi:test rit
//! `emit_py_from_import_refs` run on a native Python `from` import from inside a real extraction (f2b04c92
//! tree-sitter.ts:5175-5233). The hook runs at the file root and returns true, so the walker adds nothing.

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
        ctx.emit_py_from_import_refs(find(node, "import_from_statement").expect("from import"));
        true
    }
}

fn imports(source: &str) -> Vec<(String, u32, u32)> {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("python", Language::Python) };
    extract_tree_sitter("src/probe.py", source, &native)
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (tree-sitter.ts:5188-5216): each imported name by its local name, the alias when present, where that name
// is written; the module links nothing.
#[test]
fn each_name_links_by_its_local_name() {
    let found = imports("from pkg.mod import A, B as C\n");
    assert_eq!(found, [("A".to_string(), 1, 20), ("C".to_string(), 1, 28)]);
}

// Pinned (tree-sitter.ts:5195): `import *` names nothing.
#[test]
fn wildcard_import_links_nothing() {
    assert_eq!(imports("from pkg import *\n"), Vec::<(String, u32, u32)>::new());
}

// Pinned (tree-sitter.ts:5189-5194): a relative module is skipped and its imported name still links.
#[test]
fn relative_module_is_skipped() {
    assert_eq!(imports("from . import sub\n"), [("sub".to_string(), 1, 14)]);
}
