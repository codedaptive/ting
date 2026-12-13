//! getBodyDocstring, fork 4fdda779 languages/python.ts:29-52.

use super::python_dedent_docstring::python_dedent_docstring;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// The docstring of a definition, or of a whole file when `node` is the `module` root: the bare string literal
/// that is the first non-comment statement of its body, dedented. A parenthesized or implicitly concatenated
/// literal counts; a bytes or f-string part, an unterminated string, a tuple, or an empty result gives None.
/// Reads `string_content` rather than slicing quotes off, so `r`/`u` prefixes and both triple-quote forms work.
pub(crate) fn python_body_docstring(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let body = if node.kind() == "module" {
        node
    } else {
        node.child_by_field_name("body")?
    };
    let first = first_non_comment(body)?;
    if first.kind() != "expression_statement"
        || first.named_child_count() != 1
        || first.children(&mut first.walk()).any(|c| c.kind() == ",")
    {
        return None;
    }
    let mut literal = first.named_child(0)?;
    while literal.kind() == "parenthesized_expression" {
        literal = first_non_comment(literal)?;
    }
    let strings: Vec<Node> = if literal.kind() == "concatenated_string" {
        literal
            .named_children(&mut literal.walk())
            .filter(|c| c.kind() != "comment")
            .collect()
    } else {
        vec![literal]
    };
    let mut raw = String::new();
    for string in strings {
        if string.kind() != "string" {
            return None;
        }
        let parts: Vec<Node> = string.named_children(&mut string.walk()).collect();
        let start = parts.iter().find(|c| c.kind() == "string_start")?;
        if source.node_text(*start).contains(['b', 'B', 'f', 'F']) || !parts.iter().any(|c| c.kind() == "string_end") {
            return None;
        }
        if let Some(content) = parts.iter().find(|c| c.kind() == "string_content") {
            raw.push_str(source.node_text(*content));
        }
    }
    Some(python_dedent_docstring(&raw)).filter(|text| !text.is_empty())
}

fn first_non_comment(node: Node) -> Option<Node> {
    node.named_children(&mut node.walk()).find(|c| c.kind() != "comment")
}
