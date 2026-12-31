// codechi:test rit
//! `emit_php_use_refs` run on a native PHP `use` from inside a real extraction (f2b04c92 tree-sitter.ts:5107-5120,
//! pushPhpUseRef 5161-5173). The hook runs at the file root and returns true, so the walker adds nothing.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

struct Probe;
impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        ctx.emit_php_use_refs(find(node, "namespace_use_declaration").expect("use"));
        true
    }
}

fn imports(source: &str) -> Vec<(String, u32, u32)> {
    let native = Native { hooks: Box::new(Probe), ..Native::bound("php", Language::Php) };
    let result: ExtractionResult = extract_tree_sitter("src/probe.php", source, &native);
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (tree-sitter.ts:5114-5120, 5162-5172): `use Foo\Bar\Baz;` links the stored `Foo\Bar::Baz` at the statement.
#[test]
fn qualified_use_links_its_namespace_qualified_name() {
    assert_eq!(imports("<?php\nuse Foo\\Bar\\Baz;\n"), [("Foo\\Bar::Baz".to_string(), 2, 0)]);
}

// Pinned (tree-sitter.ts:5163): a leading `\` is no part of the stored name.
#[test]
fn leading_separator_is_dropped() {
    assert_eq!(imports("<?php\nuse \\Foo\\Bar;\n"), [("Foo::Bar".to_string(), 2, 0)]);
}

// Pinned (tree-sitter.ts:5165): a global-namespace class links nothing here.
#[test]
fn global_namespace_use_links_nothing() {
    assert_eq!(imports("<?php\nuse Baz;\n"), Vec::<(String, u32, u32)>::new());
}

// Pinned (tree-sitter.ts:5115-5116): a grouped use has no direct clause and links nothing here.
#[test]
fn grouped_use_links_nothing_here() {
    assert_eq!(imports("<?php\nuse Foo\\{A, B};\n"), Vec::<(String, u32, u32)>::new());
}
