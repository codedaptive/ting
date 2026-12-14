//! Decorator references of a declaration (f2b04c92 tree-sitter.ts extractDecoratorsFor 7059-7208).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::markup::bare_ref;

/// Decorators written as the declaration's children (Java/Kotlin/C# annotations inside its `modifiers` too) and
/// as the decorator siblings right before it, each a `decorates` ref from the node at `index`, named by its last
/// segment without generic arguments. The sibling scan starts at the language's declaration wrapper, steps over
/// the kinds the language asks it to, and stops at the first other sibling, so an earlier declaration's decorators
/// never leak in. A C# `attribute_list` is not read.
pub fn extract_decorators(ctx: &mut NativeWalker, declaration: Node, index: usize) {
    if ctx.extractor.language() == Language::Rust && declaration.kind() == "function_item" {
        mark_tauri_command(ctx, declaration, index);
    }
    let mut candidates = Vec::new();
    let mut cursor = declaration.walk();
    for child in declaration.named_children(&mut cursor) {
        candidates.push(child);
        if child.kind() == "modifiers" {
            let mut inner = child.walk();
            candidates.extend(child.named_children(&mut inner));
        }
    }
    let anchor = ctx.extractor.hooks().declaration_wrapper(declaration).unwrap_or(declaration);
    let step_over = ctx.extractor.options().decorator_step_over;
    let mut sibling = anchor.prev_named_sibling();
    while let Some(node) = sibling {
        sibling = node.prev_named_sibling();
        if step_over.contains(&node.kind()) {
            continue;
        }
        if !matches!(node.kind(), "decorator" | "annotation" | "marker_annotation") {
            break;
        }
        candidates.push(node);
    }
    for annotation in candidates {
        link_decorator(ctx, annotation, index);
    }
}

/// Rust outer attributes are siblings of the function: `#[tauri::command]` among them marks the function's
/// runtime registration for the dead-code decorator rule. Comments between attributes are stepped over.
fn mark_tauri_command(ctx: &mut NativeWalker, declaration: Node, index: usize) {
    let mut sibling = declaration.prev_named_sibling();
    while let Some(node) = sibling {
        sibling = node.prev_named_sibling();
        if matches!(node.kind(), "line_comment" | "block_comment") {
            continue;
        }
        if node.kind() != "attribute_item" {
            return;
        }
        let path = node.named_child(0).and_then(|attribute| attribute.named_child(0));
        let name: String = path.map_or_else(String::new, |p| ctx.walk_source().node_text(p).split_whitespace().collect());
        if name == "tauri::command" {
            ctx.state.result.nodes[index].decorators = Some(vec![name]);
            return;
        }
    }
}

/// One decorator's reference: its leading name, unwrapped from an invocation's callee. A Solidity
/// `modifier_invocation` runs around the function, so it is a `calls` ref.
fn link_decorator(ctx: &mut NativeWalker, annotation: Node, index: usize) {
    let kind = match annotation.kind() {
        "decorator" | "annotation" | "marker_annotation" | "attribute" => EdgeKind::Decorates,
        "modifier_invocation" => EdgeKind::Calls,
        _ => return,
    };
    let mut cursor = annotation.walk();
    let target = annotation.named_children(&mut cursor).find_map(|child| match child.kind() {
        "call_expression" => child.child_by_field_name("function").or_else(|| child.named_child(0)),
        "identifier" | "member_expression" | "scoped_identifier" | "navigation_expression" | "user_type" | "type_identifier" => {
            Some(child)
        }
        _ => None,
    });
    let Some(target) = target else {
        return;
    };
    let text = ctx.walk_source().node_text(target);
    let text = text.find('<').filter(|at| *at > 0).map_or(text, |at| &text[..at]);
    let last_separator = match (text.rfind('.'), text.rfind("::")) {
        (Some(dot), Some(colons)) => Some(dot.max(colons)),
        (dot, colons) => dot.or(colons),
    };
    let name = last_separator.map_or(text, |at| {
        let rest = &text[at + 1..];
        rest.strip_prefix([':', '.']).unwrap_or(rest)
    });
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    let (line, column) = ctx.position(ctx.state.layer.start_position(annotation).row, ctx.state.layer.start_byte(annotation));
    ctx.state.result
        .unresolved_references
        .push(bare_ref(&ctx.state.result.nodes[index].id, name.to_string(), kind, line, column));
}
