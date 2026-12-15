//! `function_bindings`: the names a function binds, for SPEC rule 64's reason 3, `captures`.

use super::node_text::node_text;
use super::own_nodes::own_nodes;
use ::shared_model::Language;
use ::tree_sitter::Node;

/// The names `function` binds: its parameters, and the locals its own `body` binds (Rust `let`, `if let`, `for`
/// and `match` patterns and closure parameters; Python assignment, `for`, `with ... as` and `:=` targets and
/// lambda parameters). Nested functions' names are theirs, not this one's.
pub(super) fn function_bindings<'c>(function: Node, body: Node, content: &'c str, language: Language) -> Vec<&'c str> {
    let mut names = Vec::new();
    if let Some(parameters) = function.child_by_field_name("parameters") {
        pattern_names(parameters, content, &mut names);
    }
    for node in own_nodes(body, language, true) {
        let field = match node.kind() {
            "let_declaration" | "let_condition" | "for_expression" | "match_arm" => "pattern",
            "closure_expression" | "lambda" => "parameters",
            "assignment" | "augmented_assignment" | "for_statement" | "for_in_clause" => "left",
            "named_expression" => "name",
            "as_pattern" => "alias",
            _ => continue,
        };
        if let Some(target) = node.child_by_field_name(field) {
            pattern_names(target, content, &mut names);
        }
    }
    names
}

/// Pushes the identifiers `pattern` binds onto `names`: every identifier in it, except inside a path, attribute or
/// subscript, a `type` (a Rust struct pattern's path, a parameter's type) or a `value` (a Python default).
fn pattern_names<'c>(pattern: Node, content: &'c str, names: &mut Vec<&'c str>) {
    match pattern.kind() {
        "identifier" => names.push(node_text(pattern, content)),
        "scoped_identifier" | "attribute" | "subscript" => {}
        _ => {
            let mut cursor = pattern.walk();
            let mut more = cursor.goto_first_child();
            while more {
                if cursor.node().is_named() && !matches!(cursor.field_name(), Some("type" | "value")) {
                    pattern_names(cursor.node(), content, names);
                }
                more = cursor.goto_next_sibling();
            }
        }
    }
}
