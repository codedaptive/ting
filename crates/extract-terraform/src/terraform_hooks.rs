//! Terraform's `visitNode`: the HCL grammar gives every construct as a `block` named by its first identifier, so
//! this hook drives the whole extraction and the default walker only descends into what it declines.

use super::{
    emit_locals, emit_references_in_body, handle_declared_block, named_child_of_kind, read_block_header,
    reference_tfvars_assignment, EmitRefsOptions, TerraformExtractor,
};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::LanguageHooks;
use ::tree_sitter::Node;

impl LanguageHooks for TerraformExtractor {
    /// Unlabelled `locals` give one constant per attribute; an unlabelled `terraform` settings block gives nothing.
    /// Unlabelled `moved`, `import` and `removed` (state migration) and `assert` (inside `check`) blocks declare no
    /// symbol: their references, scoped module ones dropped, come from the file node. A `check` block itself is
    /// declined, so the default walk reaches its scoped `data` blocks.
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if node.kind() != "block" {
            return reference_tfvars_assignment(node, ctx);
        }
        let Some(header) = read_block_header(node, &ctx.walk_source()) else {
            return false;
        };
        let body = named_child_of_kind(node, "body");
        match (header.block_type.as_str(), header.labels.is_empty()) {
            ("locals", true) => emit_locals(body, ctx),
            ("terraform", true) => {}
            ("moved" | "import" | "removed" | "assert", true) => {
                let file_id = ctx.node_stack.first().cloned();
                if let (Some(body), Some(file_id)) = (body, file_id) {
                    let opts = EmitRefsOptions { suppress_scoped: true, ..EmitRefsOptions::default() };
                    emit_references_in_body(body, ctx, &file_id, &opts);
                }
            }
            _ => return handle_declared_block(node, &header, body, ctx),
        }
        true
    }
}
