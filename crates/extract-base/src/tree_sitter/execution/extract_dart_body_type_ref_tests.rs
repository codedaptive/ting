// codechi:test rit
//! `extract_dart_body_type_ref` run on every node of a native Dart body from inside a real extraction (f2b04c92
//! tree-sitter.ts:7614-7631, #2327). The hook runs at the file root and returns true, so the walker adds nothing.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

fn every_node(node: Node, ctx: &mut ExtractorContext) {
    ctx.extract_dart_body_type_ref(node);
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        every_node(child, ctx);
    }
}

struct Probe;
impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        every_node(node, ctx);
        true
    }
}

fn references(source: &str) -> Vec<(String, u32, u32)> {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("dart", Language::Dart) };
    extract_tree_sitter("src/probe.dart", source, &native)
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (tree-sitter.ts:7621-7634): a local's declared type and a cast's type are references where they are written;
// a lowercase built-in is none.
#[test]
fn declared_and_cast_types_are_references() {
    let found = references("void f(y) {\n  Report r = make();\n  final s = y as Shape;\n  int n = 0;\n}\n");
    assert_eq!(found, [("Report".to_string(), 2, 2), ("Shape".to_string(), 3, 17)]);
}

// Pinned (tree-sitter.ts:7622-7624): a generic call read as comparisons references its type argument; a plain
// comparison names no type.
#[test]
fn misparsed_generic_call_references_its_type_argument() {
    let found = references("void f(ref, p) {\n  ref.read<Repo>(p);\n  var b = a < B;\n}\n");
    assert_eq!(found, [("Repo".to_string(), 2, 11)]);
}
