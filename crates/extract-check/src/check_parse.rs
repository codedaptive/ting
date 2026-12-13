//! `check_parse`: parse a text with one grammar and list its error and missing nodes.

use super::{ParseCheckAnswer, ParseError};
use ::extract_base::tree_sitter::{parse_source, ParseEncoding, PositionLayer};
use ::tree_sitter::{Parser, Tree};

/// Parses `text` with `grammar`, handed to tree-sitter in `encoding`: `Parses` when the root has no error,
/// `Errors` otherwise, with every error node and every missing node, those nested in an error node included, in
/// document order, and `NoTree` when the grammar does not load or the parser gives no tree.
pub(crate) fn check_parse(grammar: ::tree_sitter::Language, text: &str, encoding: ParseEncoding) -> ParseCheckAnswer {
    let mut parser = Parser::new();
    if parser.set_language(&grammar).is_err() {
        return ParseCheckAnswer::NoTree;
    }
    let Some((tree, layer)) = parse_source(&mut parser, text, encoding) else {
        return ParseCheckAnswer::NoTree;
    };
    if !tree.root_node().has_error() {
        return ParseCheckAnswer::Parses;
    }
    ParseCheckAnswer::Errors(syntax_errors(&tree, text, &layer))
}

/// Every node of `tree` with `is_error()` ("syntax error") and every node with `is_missing()` (`missing "<kind>"`),
/// in pre-order. The walk enters every node whose `has_error()` is true, error nodes included, so an error or
/// missing node nested in an error node is reported too; a missing node is a leaf.
fn syntax_errors(tree: &Tree, text: &str, layer: &PositionLayer) -> Vec<ParseError> {
    let starts = ::kernel::textutil::line_starts(text);
    let mut errors = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let message = if node.is_error() {
            Some("syntax error".to_string())
        } else if node.is_missing() {
            Some(format!("missing \"{}\"", node.kind()))
        } else {
            None
        };
        if let Some(message) = message {
            let row = node.start_position().row;
            let col = ::kernel::textutil::col16(text, &starts, row, layer.start_byte(node));
            errors.push(ParseError { line: row as u32 + 1, col, message });
        }
        if node.has_error() && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return errors;
            }
        }
    }
}
