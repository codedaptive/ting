//! Solidity's naming, declaration and import hooks (fork solidity.ts:87-92,144-281); recursive work goes back
//! through the common context.

use super::{
    fallback_receive_name, handle_container, handle_member_declaration, handle_struct_or_enum, solidity_import,
    SolidityExtractor,
};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::ImportHookOutcome;
use ::extract_base::tree_sitter::LanguageHooks;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

impl LanguageHooks for SolidityExtractor {
    /// Constructors, fallbacks and receives have no `name` field.
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        match node.kind() {
            "constructor_definition" => Some("constructor".to_string()),
            "fallback_receive_definition" => Some(fallback_receive_name(node, source)),
            _ => None,
        }
    }
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        match node.kind() {
            "contract_declaration" | "library_declaration" | "interface_declaration" => handle_container(node, ctx),
            "struct_declaration" | "enum_declaration" => {
                handle_struct_or_enum(node, ctx);
                true
            }
            // An enum value is a bare identifier with no `name` field: it is named by its own text.
            "enum_value" => {
                let source = ctx.walk_source();
                ctx.create_node(NodeKind::EnumMember, source.node_text(node), node, NodeExtra::default());
                true
            }
            "event_definition" | "error_declaration" => {
                handle_member_declaration(node, ctx);
                true
            }
            _ => false,
        }
    }
    fn extract_import(
        &self,
        node: Node,
        statement_source: &WalkSource<'_>,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        match solidity_import(node, statement_source) {
            Some(info) => ImportHookOutcome::Handled(info),
            None => ImportHookOutcome::Declined,
        }
    }
}
