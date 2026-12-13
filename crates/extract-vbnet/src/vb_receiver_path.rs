//! A VB.NET receiver as the resolver reads it (4fdda779 tree-sitter.ts:6990-7038, vbReceiverPath).

use super::{is_vb_split_new, vb_with_target};
use ::extract_base::is_js_whitespace;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// How deep a receiver path is followed before it is given up.
const MAX_DEPTH: usize = 6;

/// A name, `Me` / `MyClass` / `MyBase`, a member of one (`Me._h`, `user.Settings`), a `With` block's `.Inner`, or
/// `{T}` for a value whose type the code writes there (`DirectCast(o, T)`, `New T(…)`). None for anything else: an
/// index, a call's result, a built-in or .NET type, which no declaration here types.
pub(crate) fn vb_receiver_path(node: Node, source: &WalkSource<'_>) -> Option<String> {
    path_at(node, source, 0)
}

fn path_at(node: Node, source: &WalkSource<'_>, depth: usize) -> Option<String> {
    if depth > MAX_DEPTH {
        return None;
    }
    match node.kind() {
        "identifier" => Some(source.node_text(node).to_string()),
        "me_expression" => Some("Me".to_string()),
        "myclass_expression" => Some("MyClass".to_string()),
        "mybase_expression" => Some("MyBase".to_string()),
        "parenthesized_expression" => path_at(node.named_child(0)?, source, depth + 1),
        "member_access_expression" | "with_member_access_expression" => member_path(node, source, depth),
        "cast_expression" | "object_creation_expression" => written_type(node, source),
        _ => None,
    }
}

/// `head.Member` for a member access through a receiver path, or a `With` block's `.Member`.
fn member_path(node: Node, source: &WalkSource<'_>, depth: usize) -> Option<String> {
    let through = node.kind() == "member_access_expression";
    let member = if through { node.child_by_field_name("member") } else { node.named_child(0) };
    let member = member.filter(|m| m.kind() == "identifier")?;
    let object = if through { node.child_by_field_name("object") } else { vb_with_target(node, source) };
    if through && object.is_some_and(is_vb_split_new) {
        return None;
    }
    let head = path_at(object?, source, depth + 1)?;
    Some(format!("{head}.{}", source.node_text(member)))
}

/// `{T}` for the type a cast or a `New` writes, whitespace runs collapsed. `New T()` parses as an array type whose
/// rank is the constructor's empty parentheses.
fn written_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut ty = node.child_by_field_name("type");
    if node.kind() == "object_creation_expression" {
        if let Some(array) = ty.filter(|t| t.kind() == "array_type") {
            let mut cursor = array.walk();
            let rank = array.named_children(&mut cursor).find(|c| c.kind() == "array_rank_specifier");
            let empty = rank.is_some_and(|r| is_empty_parens(source.node_text(r)));
            ty = if empty { array.child_by_field_name("element_type") } else { None };
        }
    }
    let ty = ty.filter(|t| !matches!(t.kind(), "predefined_type" | "array_type"))?;
    let written = collapse_whitespace(source.node_text(ty));
    let dotnet = ["System.", "Microsoft.", "My."]
        .iter()
        .any(|root| written.get(..root.len()).is_some_and(|head| head.eq_ignore_ascii_case(root)));
    (!dotnet).then(|| format!("{{{written}}}"))
}

/// `/^\(\s*\)$/`.
fn is_empty_parens(text: &str) -> bool {
    text.strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
        .is_some_and(|inner| inner.chars().all(is_js_whitespace))
}

/// Every run of JavaScript whitespace as one space (`/\s+/g` replaced by `' '`).
fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_run = false;
    for c in text.chars() {
        if is_js_whitespace(c) {
            if !in_run {
                out.push(' ');
            }
            in_run = true;
        } else {
            out.push(c);
            in_run = false;
        }
    }
    out
}
