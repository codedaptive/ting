use super::{ParseCheckAnswer, ParseError};
use ::extract_base::tree_sitter::{parse_source, ParseEncoding, PositionLayer};
use ::tree_sitter::{Node, Parser, Tree};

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

fn syntax_errors(tree: &Tree, text: &str, layer: &PositionLayer) -> Vec<ParseError> {
    let starts = ::kernel::textutil::line_starts(text);
    let error_at = |node: Node<'_>, message: String| {
        let row = node.start_position().row;
        let col = ::kernel::textutil::col16(text, &starts, row, layer.start_byte(node));
        ParseError { line: row as u32 + 1, col, message }
    };
    let mut errors = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.is_error() {
            errors.push(error_at(node, "syntax error".to_string()));
        } else if node.is_missing() {
            errors.push(error_at(node, format!("missing \"{}\"", node.kind())));
        }
        if node.has_error() && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                if errors.is_empty() {
                    errors.push(error_at(deepest_node_with_error(tree), "syntax error".to_string()));
                }
                return errors;
            }
        }
    }
}

fn deepest_node_with_error(tree: &Tree) -> Node<'_> {
    let mut cursor = tree.walk();
    let mut deepest = cursor.node();
    let mut deepest_depth = cursor.depth();
    loop {
        let node = cursor.node();
        if node.has_error() {
            if cursor.depth() > deepest_depth {
                deepest = node;
                deepest_depth = cursor.depth();
            }
            if cursor.goto_first_child() {
                continue;
            }
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return deepest;
            }
        }
    }
}
