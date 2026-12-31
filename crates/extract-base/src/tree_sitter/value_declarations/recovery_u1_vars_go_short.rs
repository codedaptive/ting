// codechi:test zit
//! Recovery U1, Go short declarations: the pinned short_var_declaration branch of extractVariable. No native caller
//! reaches it: a top-level `:=` is not Go, and visitFunctionBody (tree-sitter.ts:7461-7745) never calls the
//! extractor's visitNode hook, which only dispatchNode calls (1565-1567). So a test-only declaration hook takes the
//! top-level function itself and hands each native short declaration in its body to the variable extractor, as the
//! pinned branch would receive it.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, nodes_named};
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

struct ShortDeclarationHandler;

impl LanguageHooks for ShortDeclarationHandler {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if node.kind() != "function_declaration" {
            return false;
        }
        hand_short_declarations(node, ctx);
        true
    }
}

fn hand_short_declarations(node: Node, ctx: &mut ExtractorContext) {
    if node.kind() == "short_var_declaration" {
        let _ = ctx.extract_variable(node);
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        hand_short_declarations(child, ctx);
    }
}

fn go_handled() -> Native {
    let mut native = Native::new("go", Language::Go);
    native.hooks = Box::new(ShortDeclarationHandler);
    native
}

// tree-sitter.ts:4196-4213: every identifier of the left expression_list becomes a variable previewed by the whole
// right side.
#[test]
fn recovery_u1_go_short_declaration_mints_each_identifier_with_the_right_side_preview() {
    let result = extract_checked("src/app.go", "package p\n\nfunc f() {\n\tx, y := 1, g()\n}\n", &go_handled());
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some("= 1, g()"))]);
    assert_eq!(nodes_named(&result, "y"), vec![(NodeKind::Variable, Some("= 1, g()"))]);
}

// tree-sitter.ts:4202-4203: only identifier children of the left list are bindings; a selector target is not.
#[test]
fn recovery_u1_go_short_declaration_skips_a_non_identifier_left_element() {
    let result = extract_checked("src/app.go", "package p\n\nfunc f() {\n\tx, a.b := 1, 2\n}\n", &go_handled());
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some("= 1, 2"))]);
    assert!(kinds_named(&result, "b").is_empty());
    assert!(kinds_named(&result, "a.b").is_empty());
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Variable).count(), 1);
}

// tree-sitter.ts:4208-4209: a right side of one hundred characters keeps them all and adds an ellipsis.
#[test]
fn recovery_u1_go_short_declaration_preview_of_one_hundred_characters_gets_an_ellipsis() {
    let value = format!("\"{}\"", "a".repeat(98));
    let signature = format!("= {value}...");
    let source = format!("package p\n\nfunc f() {{\n\ts := {value}\n}}\n");
    let result = extract_checked("src/app.go", &source, &go_handled());
    assert_eq!(nodes_named(&result, "s"), vec![(NodeKind::Variable, Some(signature.as_str()))]);
}
