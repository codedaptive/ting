//! nix.ts:221-235: NixOS and home-manager module lists (`imports = [ ./hardware.nix ../common ]`, the flake-era
//! `modules = [ ./configuration.nix ]`) reference files without an `import` call.

use super::{emit_file_import, is_static_project_path, js_trimmed};
use ::extract_base::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

/// When the binding `name`'s last segment is `imports` or `modules` and `value` is a list, an import for each entry
/// that is a literal static project path. Variables and interpolations stay dynamic: silent beats wrong.
pub fn emit_module_list_imports(ctx: &mut ExtractorContext, name: &str, value: Node) {
    let final_segment = name.rsplit('.').next();
    if !matches!(final_segment, Some("imports" | "modules")) || value.kind() != "list_expression" {
        return;
    }
    let source = ctx.walk_source();
    let mut cursor = value.walk();
    for child in value.named_children(&mut cursor) {
        if child.kind() != "path_expression" {
            continue;
        }
        let entry = js_trimmed(source.node_text(child));
        if is_static_project_path(entry) {
            emit_file_import(ctx, entry, child);
        }
    }
}
