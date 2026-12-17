// codechi:test rit
//! `emit_ruby_require_refs` run on a native Ruby `require` from inside a real extraction of
//! `app/models/user.rb` (f2b04c92 tree-sitter.ts:5122-5159). The hook runs at the file root and returns true, so the
//! walker adds nothing.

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
        ctx.emit_ruby_require_refs(find(node, "call").expect("call"));
        true
    }
}

/// The `imports` names one statement links.
fn imports(statement: &str) -> Vec<String> {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("ruby", Language::Ruby) };
    extract_tree_sitter("app/models/user.rb", &format!("{statement}\n"), &native)
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| r.reference_name.clone())
        .collect()
}

// Pinned (tree-sitter.ts:5147-5151): a load-path `require` keeps its path and gets `.rb`.
#[test]
fn load_path_require_links_the_file() {
    assert_eq!(imports("require \"sidekiq/fetch\""), ["sidekiq/fetch.rb"]);
    assert_eq!(imports("require \"a/b.rb\""), ["a/b.rb"]);
}

// Pinned (tree-sitter.ts:5142-5146): `require_relative` resolves against this file's folder, normalized.
#[test]
fn require_relative_resolves_against_the_file_folder() {
    assert_eq!(imports("require_relative \"../lib/foo\""), ["app/lib/foo.rb"]);
    assert_eq!(imports("require_relative \"helper\""), ["app/models/helper.rb"]);
    assert_eq!(imports("require_relative \"./a/../b\""), ["app/models/b.rb"]);
}

// Pinned (tree-sitter.ts:5150): a bare gem or stdlib require is external and links nothing.
#[test]
fn bare_require_links_nothing() {
    assert_eq!(imports("require \"json\""), Vec::<String>::new());
}

// Pinned (tree-sitter.ts:5134): any other method links nothing.
#[test]
fn other_method_links_nothing() {
    assert_eq!(imports("load \"lib/tasks\""), Vec::<String>::new());
}
