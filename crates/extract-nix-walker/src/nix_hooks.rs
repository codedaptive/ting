//! nix.ts:189-323 `visitNode`: Nix's four constructs, each handled whole; the walker's ladder takes the rest.

use super::{handle_apply_expression, handle_binding, handle_function_expression, handle_inherit, NixExtractor};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::LanguageHooks;
use ::tree_sitter::Node;

impl LanguageHooks for NixExtractor {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        match node.kind() {
            "binding" => handle_binding(node, ctx),
            "function_expression" => {
                handle_function_expression(node, ctx);
                true
            }
            "inherit" | "inherit_from" => {
                handle_inherit(node, ctx);
                true
            }
            "apply_expression" => {
                handle_apply_expression(node, ctx);
                true
            }
            _ => false,
        }
    }
}
