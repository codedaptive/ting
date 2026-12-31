// codechi:test rit
//! `ExtractorContext`: the per-extraction state a hook reads. A `begin_file` probe records what it sees as Constant
//! nodes, so each assertion reads the extraction's output (f2b04c92 tree-sitter.ts:837-924, walkDeclaredTypes
//! 1019-1022).

use super::members_types::native_fixture::Native;
use super::{extract_tree_sitter, ExtractorContext, LanguageHooks, NodeExtra};
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

struct Probe;
impl LanguageHooks for Probe {
    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        let names = [
            format!("declared:{}", ctx.walk_declared_types),
            format!("namespaces:{}", ctx.namespace_prefix.len()),
            format!("path-owners:{}", ctx.object_path_owners.len()),
            format!("rust-types:{}", ctx.rust_type_ids.len()),
            format!("re-exports-as-written:{:?}", ctx.re_exports_as_written),
            format!("re-export-imports:{}", ctx.re_export_imports),
        ];
        for name in names {
            ctx.create_node(NodeKind::Constant, &name, root, NodeExtra::default());
        }
    }
}

fn probe(grammar: &'static str, language: Language, path: &str, source: &str) -> ExtractionResult {
    let mut native = Native::new(grammar, language);
    native.structs = &["struct_specifier", "struct_item"];
    native.hooks = Box::new(Probe);
    extract_tree_sitter(path, source, &native)
}

fn saw(result: &ExtractionResult, name: &str) -> bool {
    result.nodes.iter().any(|n| n.name == name && n.kind == NodeKind::Constant)
}

// tree-sitter.ts:1019-1022: C always walks the types its declarations define.
#[test]
fn c_walks_declared_types() {
    assert!(saw(&probe("c", Language::C, "src/a.c", "int a = 1;"), "declared:true"));
}

// tree-sitter.ts:1019-1022: C++ walks them on a tree without errors.
#[test]
fn clean_cpp_walks_declared_types() {
    assert!(saw(&probe("cpp", Language::Cpp, "src/a.cpp", "int a = 1;"), "declared:true"));
}

// tree-sitter.ts:868, 1019-1022: any other language never does.
#[test]
fn rust_does_not_walk_declared_types() {
    assert!(saw(&probe("rust", Language::Rust, "src/a.rs", "struct S { a: u8 }"), "declared:false"));
}

// tree-sitter.ts:837, 844, 850, 911, 924: each extraction starts with no namespaces, path owners, Rust type IDs,
// re-export verdict or re-export imports.
#[test]
fn every_extraction_starts_with_fresh_state() {
    let result = probe("cpp", Language::Cpp, "src/a.cpp", "namespace n { struct S { int a; }; }");
    let fresh = [
        "namespaces:0",
        "path-owners:0",
        "rust-types:0",
        "re-exports-as-written:None",
        "re-export-imports:0",
    ];
    assert!(fresh.iter().all(|name| saw(&result, name)), "{:?}", result.nodes);
}

// Header contract: no state outlives its extraction, so a second file through the same extractor starts fresh after
// a first that created a type inside a namespace.
#[test]
fn no_state_carries_over_to_the_next_extraction() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.structs = &["struct_specifier"];
    native.hooks = Box::new(Probe);
    extract_tree_sitter("src/a.cpp", "namespace n { struct S { int a; }; }", &native);
    let second = extract_tree_sitter("src/b.cpp", "int b = 2;", &native);
    assert!(["namespaces:0", "rust-types:0"].iter().all(|name| saw(&second, name)));
}
