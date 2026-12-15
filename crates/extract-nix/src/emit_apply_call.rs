//! nix.ts:289-313: the call an apply chain makes, and the file a `callPackage` chain loads.

use super::{callee_name, emit_file_import, first_apply_argument, is_call_package_name, static_import_path};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;

/// A `calls` reference to the chain's head (`callee_name`) unless that is `import` or `builtins.import`; for a
/// `callPackage` head, an import of the chain's first argument when it is a static project path. Both at `node`.
pub(crate) fn emit_apply_call(node: Node, ctx: &mut ExtractorContext) {
    let Some(callee) = callee_name(node, &ctx.walk_source()) else {
        return;
    };
    if callee != "import" && callee != "builtins.import" {
        ctx.add_ref(callee.clone(), EdgeKind::Calls, node);
    }
    if !is_call_package_name(&callee) {
        return;
    }
    if let Some(path) = first_apply_argument(node).and_then(|arg| static_import_path(arg, &ctx.walk_source())) {
        emit_file_import(ctx, &path, node);
    }
}
