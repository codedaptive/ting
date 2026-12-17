// codechi:test rit
//! `extract_cpp_stack_construction` run on a native C++ declaration from inside a real extraction (f2b04c92
//! tree-sitter.ts:7531-7565, #1035, #1839). The hook runs at the file root and returns true, so the walker adds nothing.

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
        ctx.extract_cpp_stack_construction(find(node, "declaration").expect("declaration"));
        true
    }
}

fn extract(declaration: &str) -> ExtractionResult {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("cpp", Language::Cpp) };
    extract_tree_sitter("src/probe.cpp", &format!("void f() {{ {declaration} }}\n"), &native)
}

fn named(result: &ExtractionResult, kind: EdgeKind) -> Vec<String> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.clone())
        .collect()
}

// Pinned (tree-sitter.ts:7542-7564): an initialized declaration instantiates its type and calls the constructor by
// its argument count.
#[test]
fn initialized_declaration_instantiates_and_calls_the_constructor() {
    let result = extract("Calculator calc(0);");
    assert_eq!(named(&result, EdgeKind::Instantiates), ["Calculator"]);
    assert_eq!(named(&result, EdgeKind::Calls), ["Calculator::Calculator/1"]);
}

// Pinned (tree-sitter.ts:7543-7544, 7550-7562): default construction calls the constructor without instantiating;
// the class keeps its scope and drops its template arguments.
#[test]
fn default_construction_calls_the_scoped_constructor() {
    let result = extract("ns::Widget<int> w;");
    assert_eq!(named(&result, EdgeKind::Instantiates), Vec::<String>::new());
    assert_eq!(named(&result, EdgeKind::Calls), ["ns::Widget::Widget/0"]);
}

// Pinned (tree-sitter.ts:7556-7562): each constructed object is its own constructor call.
#[test]
fn each_declarator_calls_its_own_constructor() {
    let result = extract("Widget a, b{1};");
    assert_eq!(named(&result, EdgeKind::Calls), ["Widget::Widget/0", "Widget::Widget/1"]);
}

// Pinned (tree-sitter.ts:6674-6682, 7544-7551): a primitive declaration constructs nothing.
#[test]
fn primitive_declaration_constructs_nothing() {
    let result = extract("int x(0);");
    assert!(result.unresolved_references.is_empty(), "{:?}", result.unresolved_references);
}
