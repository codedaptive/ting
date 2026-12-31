// codechi:test rit
//! `extract_kotlin_infix_call` run on native Kotlin infix expressions from inside a real extraction (f2b04c92
//! tree-sitter.ts:5283-5306). The hook runs at the file root and returns true, so the walker adds nothing.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

fn infix_calls(node: Node, ctx: &mut ExtractorContext) {
    if node.kind() == "infix_expression" {
        ctx.extract_kotlin_infix_call(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        infix_calls(child, ctx);
    }
}

struct Probe;
impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        infix_calls(node, ctx);
        true
    }
}

fn calls(source: &str) -> Vec<(String, u32, u32)> {
    let native = Native { calls: &[], hooks: Box::new(Probe), ..Native::bound("kotlin", Language::Kotlin) };
    extract_tree_sitter("src/probe.kt", source, &native)
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (tree-sitter.ts:5293-5304): a plain-name left operand is the receiver, at the expression's start.
#[test]
fn plain_name_receiver_calls_receiver_dot_function() {
    assert_eq!(calls("val a = x shouldBe y\n"), [("x.shouldBe".to_string(), 1, 8)]);
}

// Pinned (tree-sitter.ts:5298-5301): any other left operand calls the bare infix function.
#[test]
fn member_chain_receiver_calls_the_bare_function() {
    assert_eq!(calls("val b = Users.id eq id1\n"), [("eq".to_string(), 1, 8)]);
}

// Pinned (tree-sitter.ts:5295): a literal left operand calls a builtin and emits nothing.
#[test]
fn literal_receiver_emits_nothing() {
    assert_eq!(calls("val c = 1 to 2\n"), Vec::<(String, u32, u32)>::new());
}
