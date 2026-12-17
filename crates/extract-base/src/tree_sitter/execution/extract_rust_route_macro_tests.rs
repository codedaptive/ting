// codechi:test rit
//! `extract_rust_route_macro` run on native Rust macro invocations from inside a real extraction (f2b04c92
//! tree-sitter.ts:7219-7276). The hook runs at the file root and returns true, so the walker adds nothing.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

fn route_macros(node: Node, ctx: &mut ExtractorContext) {
    if node.kind() == "macro_invocation" {
        ctx.extract_rust_route_macro(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        route_macros(child, ctx);
    }
}

struct Probe;
impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        route_macros(node, ctx);
        true
    }
}

fn references(source: &str) -> Vec<(String, u32, u32)> {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("rust", Language::Rust) };
    extract_tree_sitter("src/probe.rs", source, &native)
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (tree-sitter.ts:7233-7275): each comma-separated run of identifiers in `routes![…]` / `catchers![…]` is one
// path, referenced at its first token.
#[test]
fn route_macro_references_each_handler_path() {
    let source = "fn f() {\n    rocket::build().mount(\"/\", routes![api::get_user, health]);\n    catchers![not_found];\n}\n";
    let found = references(source);
    let at = |name: &str, line: u32, column: u32| (name.to_string(), line, column);
    assert_eq!(found, [at("api::get_user", 2, 39), at("health", 2, 54), at("not_found", 3, 14)]);
}

// Pinned (tree-sitter.ts:7236-7238): any other macro references nothing.
#[test]
fn other_macro_references_nothing() {
    assert_eq!(references("fn f() {\n    vec![a, b];\n}\n"), Vec::<(String, u32, u32)>::new());
}

// Pinned (tree-sitter.ts:7264-7275): only the top token tree is read, so a bracketed group inside names nothing.
#[test]
fn nested_token_tree_names_nothing() {
    let found = references("fn f() {\n    routes![a, (b, c)];\n}\n");
    assert_eq!(found, [("a".to_string(), 2, 12)]);
}
