//! A `module "M"` block wired across the module boundary with `:`-scoped references, the spellings the fork's
//! Terraform framework resolver bridges. Tessera does not have that resolver yet, so here they stay unresolved. A
//! plain qualified name would let the generic matcher bind a same-named symbol in an unrelated module, and a wrong
//! edge is worse than none.

use super::{find_string_lit, named_child_of_kind, push_ref, string_lit_value};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;

/// Attributes that configure the module call itself rather than set one of the child module's input variables.
const MODULE_META_ARGS: [&str; 6] = ["source", "version", "count", "for_each", "providers", "depends_on"];

/// `module.M:file` (imports, on the block) to the source directory's entry file when `source` is a local `./` or
/// `../` path: a registry or git source stays a visible boundary instead of a guessed edge. `module.M:var.<input>`
/// (references, on the attribute) to the child's `variable "<input>"` for every other non-meta attribute.
pub(crate) fn emit_module_wiring(module_name: &str, block: Node, body: Node, ctx: &mut ExtractorContext, from: &str) {
    let source = ctx.walk_source();
    let mut cursor = body.walk();
    for attr in body.named_children(&mut cursor).filter(|c| c.kind() == "attribute") {
        let Some(id) = named_child_of_kind(attr, "identifier") else {
            continue;
        };
        let attr_name = source.node_text(id);
        if attr_name == "source" {
            let lit = named_child_of_kind(attr, "expression").and_then(find_string_lit);
            let module_source = lit.map(|lit| string_lit_value(lit, &source)).unwrap_or_default();
            if module_source.starts_with("./") || module_source.starts_with("../") {
                push_ref(ctx, from, format!("module.{module_name}:file"), EdgeKind::Imports, block);
            }
        } else if !MODULE_META_ARGS.contains(&attr_name) {
            push_ref(ctx, from, format!("module.{module_name}:var.{attr_name}"), EdgeKind::References, attr);
        }
    }
}
