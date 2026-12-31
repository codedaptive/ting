// codechi:test rit
//! `extract_hooked_import` through native extractions whose import hook handles the statement (f2b04c92
//! tree-sitter.ts:4775-4835).

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::ImportHookOutcome;
use crate::tree_sitter::ImportInfo;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// An import hook that handles every statement as the module `module`.
struct Handled {
    module: &'static str,
    handled_refs: bool,
}

impl LanguageHooks for Handled {
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: self.module.to_string(),
            signature: statement_source.node_text(node).to_string(),
            handled_refs: self.handled_refs,
        })
    }
}

fn extract(grammar: &'static str, language: Language, imports: &'static [&'static str], hook: Handled, source: &str) -> ExtractionResult {
    let native = Native { imports, calls: &[], hooks: Box::new(hook), ..Native::bound(grammar, language) };
    extract_tree_sitter("lib/probe.x", source, &native)
}

fn imported(result: &ExtractionResult) -> Vec<&str> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| r.reference_name.as_str())
        .collect()
}

// Pinned (tree-sitter.ts:4776-4780): the hook's module is an import node signed with the hook's signature.
#[test]
fn hook_module_becomes_an_import_node() {
    let hook = Handled { module: "pkg", handled_refs: false };
    let result = extract("python", Language::Python, &["import_from_statement"], hook, "from pkg import A\n");
    let node = result.nodes.iter().find(|n| n.name == "pkg").expect("import node");
    assert_eq!((node.kind, node.signature.as_deref()), (NodeKind::Import, Some("from pkg import A")));
}

// Pinned (tree-sitter.ts:4782-4793, 4808-4811): the module reference comes first, then Python's `from` names.
#[test]
fn module_reference_precedes_the_python_bindings() {
    let hook = Handled { module: "pkg", handled_refs: false };
    let result = extract("python", Language::Python, &["import_from_statement"], hook, "from pkg import A, B as C\n");
    assert_eq!(imported(&result), ["pkg", "A", "C"]);
}

// Pinned (tree-sitter.ts:4782): a hook that handled the references suppresses the module reference only.
#[test]
fn handled_refs_suppress_only_the_module_reference() {
    let hook = Handled { module: "pkg", handled_refs: true };
    let result = extract("python", Language::Python, &["import_from_statement"], hook, "from pkg import A\n");
    assert_eq!(imported(&result), ["A"]);
}

// Pinned (tree-sitter.ts:4782, 4816-4819): an empty module name links no module.
#[test]
fn empty_module_links_no_module() {
    let hook = Handled { module: "", handled_refs: false };
    let result = extract("rust", Language::Rust, &["use_declaration"], hook, "use crate::m::Item;\n");
    assert_eq!(imported(&result), ["crate::m::Item"]);
}

// Pinned (tree-sitter.ts:4823-4833): PHP `use` and Ruby `require` link their bindings after the module.
#[test]
fn php_use_and_ruby_require_link_their_targets() {
    let hook = Handled { module: "m", handled_refs: false };
    let result = extract("php", Language::Php, &["namespace_use_declaration"], hook, "<?php\nuse Foo\\Bar\\Baz;\n");
    assert_eq!(imported(&result), ["m", "Foo\\Bar::Baz"]);
    let hook = Handled { module: "m", handled_refs: false };
    let result = extract("ruby", Language::Ruby, &["call"], hook, "require \"lib/foo\"\n");
    assert_eq!(imported(&result), ["m", "lib/foo.rb"]);
}

// Pinned (tree-sitter.ts:4794-4834): a language with no binding emitter links the module alone.
#[test]
fn go_import_links_the_module_alone() {
    let hook = Handled { module: "fmt", handled_refs: false };
    let result = extract("go", Language::Go, &["import_declaration"], hook, "package p\nimport \"fmt\"\n");
    assert_eq!(imported(&result), ["fmt"]);
}
