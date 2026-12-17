// codechi:test rit
//! Sibling tests for `push_php_use_ref` (f2b04c92 tree-sitter.ts:5161-5173), reached on native PHP parses through
//! its two callers: the single `use` binding pass and the grouped `use X\{A, B}` import.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::ImportHookOutcome;
use crate::tree_sitter::ImportInfo;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Handles a single `use` and owns its module reference, so only the binding pass links it; declines a grouped
/// `use`, which the inline import path then links clause by clause.
struct SingleUse;
impl LanguageHooks for SingleUse {
    fn extract_import(
        &self,
        node: Node,
        statement_source: &WalkSource<'_>,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        let mut cursor = node.walk();
        if !node.named_children(&mut cursor).any(|c| c.kind() == "namespace_use_clause") {
            return ImportHookOutcome::Declined;
        }
        let statement = statement_source.node_text(node).to_string();
        ImportHookOutcome::Handled(ImportInfo {
            module_name: statement.clone(),
            signature: statement,
            handled_refs: true,
        })
    }
}

/// The `imports` reference names the file's `use` statements emit, in order.
fn use_refs(source: &str) -> Vec<String> {
    let native = Native {
        imports: &["namespace_use_declaration"],
        hooks: Box::new(SingleUse),
        ..Native::bound("php", Language::Php)
    };
    extract_tree_sitter("src/test.php", source, &native)
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| r.reference_name.clone())
        .collect()
}

// tree-sitter.ts:5163-5168: `Foo\Qux` links `Foo::Qux`, the class under its namespace.
#[test]
fn a_namespaced_use_links_namespace_and_class() {
    assert_eq!(use_refs("<?php\nuse Foo\\Qux;\n"), ["Foo::Qux"]);
}

// tree-sitter.ts:5164-5168: only the last separator splits; the namespace keeps its inner backslashes.
#[test]
fn only_the_last_separator_splits_the_name() {
    let refs = use_refs("<?php\nuse App\\Contracts\\Auth\\Factory;\n");
    assert_eq!(refs, ["App\\Contracts\\Auth::Factory"]);
}

// tree-sitter.ts:5163: one leading backslash of a fully qualified name is dropped.
#[test]
fn a_leading_backslash_is_dropped() {
    assert_eq!(use_refs("<?php\nuse \\Foo\\Bar\\Baz;\n"), ["Foo\\Bar::Baz"]);
}

// tree-sitter.ts:5165: a global-namespace class already matches by its simple name and links nothing here.
#[test]
fn a_global_namespace_use_links_nothing() {
    assert!(use_refs("<?php\nuse Countable;\n").is_empty());
}

// tree-sitter.ts:5161-5173 (via the grouped import): each grouped clause links under the group's namespace.
#[test]
fn each_grouped_clause_links_under_the_group_namespace() {
    let refs = use_refs("<?php\nuse Foo\\Bar\\{A, B};\n");
    assert_eq!(refs, ["Foo\\Bar::A", "Foo\\Bar::B"]);
}
