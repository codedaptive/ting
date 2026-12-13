//! The addresses one `variable_expr` names: its head identifier and the `get_attr` segments that follow it.

use super::{named_child_of_kind, qualify_reference};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// Iterators, meta-arguments and Terraform's own values (`each.key`, `count.index`, `self.id`, `path.module`,
/// `terraform.workspace`): never project symbols.
const BUILTIN_HEADS: [&str; 5] = ["each", "count", "self", "path", "terraform"];

/// Literals that are never references.
const BUILTIN_KEYWORDS: [&str; 3] = ["null", "true", "false"];

/// The grammar flattens `_expr_term` onto `expression`, so the chain is the `variable_expr`'s following named
/// siblings: each `get_attr` adds a segment, index and splat steps (`[0]`, `[*]`, `.*`) are passed over, and
/// anything else ends the chain.
pub(crate) fn emit_ref_from_variable_expr(var_expr: Node, source: &WalkSource<'_>) -> Vec<String> {
    let Some(id) = named_child_of_kind(var_expr, "identifier") else {
        return Vec::new();
    };
    let head = source.node_text(id);
    if BUILTIN_HEADS.contains(&head) || BUILTIN_KEYWORDS.contains(&head) {
        return Vec::new();
    }
    let mut attrs = Vec::new();
    let mut cursor = var_expr.next_named_sibling();
    while let Some(step) = cursor {
        match step.kind() {
            "get_attr" => {
                let Some(attr) = named_child_of_kind(step, "identifier") else {
                    break;
                };
                attrs.push(source.node_text(attr).to_string());
            }
            "index" | "new_index" | "legacy_index" | "splat" | "attr_splat" | "full_splat" => {}
            _ => break,
        }
        cursor = step.next_named_sibling();
    }
    qualify_reference(head, &attrs)
}
