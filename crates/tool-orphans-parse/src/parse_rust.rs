//! `parse_rust`: one Rust parse's reading for the orphan rules.

use extract_base::rust::RustExtractor;
use tree_sitter::Node;

use super::add_decl::add_decl;
use super::parse_tree::parse_tree;
use super::point_row_col::point_row_col;
use super::{Decl, FileParse, LineSpan};

/// The items of `source` marked as tests and its `#[cfg(test)]` module ranges, or `None` when the Rust grammar
/// cannot be set or the parse runs past the request-time budget.
///
/// A test item is the item after an outer attribute whose path ends in `test` (`#[test]`, `#[tokio::test]`,
/// `#[a::b::test]`, on however many lines) or is `rstest`. A `#[cfg(test)]` range is an inline module's 1-based
/// lines, from the nearest `#[cfg(test)]` before it to its closing brace; a comment inside the attribute's argument
/// list is ignored. The outer attributes are collected in one forward pass over each node's children: they stay
/// pending across comments and are dropped at any other child, so an attribute of the item above marks nothing,
/// and nor does attribute text inside a string or a comment. Not matched: `#[cfg(test)] mod x;` (no body here),
/// an inner `#![cfg(test)]`, a compound `cfg(all(test, ..))`.
pub fn parse_rust(source: &str) -> Option<FileParse> {
    let tree = parse_tree(&RustExtractor, source)?;
    let mut parse = FileParse::default();
    let mut stack = vec![tree.root_node()];
    while let Some(n) = stack.pop() {
        let mut pending: Vec<Node> = Vec::new();
        let mut cursor = n.walk();
        for c in n.named_children(&mut cursor) {
            stack.push(c);
            if is_rust_comment(c) {
                continue;
            }
            if c.kind() == "attribute_item" {
                pending.push(c);
                continue;
            }
            if !pending.is_empty() {
                mark_item(c, &pending, source, &mut parse);
                pending.clear();
            }
        }
    }
    // A stable sort, as the fork's `Array.prototype.sort`: ranges with one start keep the order they were found in.
    parse.cfg_test.sort_by_key(|span| span.start);
    Some(parse)
}

/// Records what the outer attributes `pending` say about `item`: a `#[cfg(test)]` module range, a test mark.
fn mark_item(item: Node, pending: &[Node], source: &str, parse: &mut FileParse) {
    if item.kind() == "mod_item" && item.child_by_field_name("body").is_some() {
        if let Some(attr) = pending.iter().rev().find(|a| is_cfg_test(**a, source)) {
            parse.cfg_test.push(LineSpan {
                start: point_row_col(attr.start_position()).0.saturating_add(1),
                end: point_row_col(item.end_position()).0.saturating_add(1),
            });
        }
    }
    if !pending.iter().any(|a| is_rust_test_attribute(*a, source)) {
        return;
    }
    let Some(name) = item.child_by_field_name("name") else {
        return;
    };
    let (row, col) = point_row_col(item.start_position());
    add_decl(
        &mut parse.decls,
        Decl {
            row,
            col,
            name: source[name.byte_range()].to_string(),
            test: true,
            main: false,
            type_path: None,
            extension: false,
            requirements: None,
        },
    );
}

/// A comment node of the Rust grammar (doc comments included).
fn is_rust_comment(n: Node) -> bool {
    matches!(n.kind(), "line_comment" | "block_comment")
}

/// Whether `n` is an identifier whose text is `text`.
fn is_identifier(n: Option<Node>, text: &str, source: &str) -> bool {
    n.is_some_and(|n| n.kind() == "identifier" && &source[n.byte_range()] == text)
}

/// Whether an `attribute_item` is exactly `#[cfg(test)]`: the path `cfg` and the one argument `test`. A comment
/// inside the argument list is not an argument and is ignored.
fn is_cfg_test(item: Node, source: &str) -> bool {
    let Some(attr) = item.named_child(0).filter(|a| a.kind() == "attribute") else {
        return false;
    };
    let parts: Vec<Node> = attr
        .child_by_field_name("arguments")
        .map(|args| args.named_children(&mut args.walk()).filter(|c| !is_rust_comment(*c)).collect())
        .unwrap_or_default();
    let only = match parts.as_slice() {
        [one] => Some(*one),
        _ => None,
    };
    is_identifier(attr.named_child(0), "cfg", source) && is_identifier(only, "test", source)
}

/// Whether an `attribute_item` is a test attribute: its path (`test`, `tokio::test`, `a::b::test`) ends in `test`
/// or `rstest`. Its arguments do not matter.
fn is_rust_test_attribute(item: Node, source: &str) -> bool {
    let Some(attr) = item.named_child(0).filter(|a| a.kind() == "attribute") else {
        return false;
    };
    let last = match attr.named_child(0) {
        Some(path) if path.kind() == "scoped_identifier" => path.child_by_field_name("name"),
        Some(path) if path.kind() == "identifier" => Some(path),
        _ => None,
    };
    last.is_some_and(|l| matches!(&source[l.byte_range()], "test" | "rstest"))
}
