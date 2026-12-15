//! nix.ts:154-172 `emitFileImport`: an import node and an unresolved `imports` reference for a static project path.

use super::js_trimmed;
use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::shared_model::{EdgeKind, NodeKind};
use ::source_model::utf16_prefix_lossy;
use ::tree_sitter::Node;

/// Creates an import named `import_path` at `anchor` (signature: its trimmed text, the first 100 UTF-16 units), and
/// when it was created, an `imports` reference to `import_path` from the current scope at `anchor`'s start.
pub fn emit_file_import(ctx: &mut ExtractorContext, import_path: &str, anchor: Node) {
    let signature = utf16_prefix_lossy(js_trimmed(ctx.walk_source().node_text(anchor)), 100);
    let created = ctx.create_node(
        NodeKind::Import,
        import_path,
        anchor,
        NodeExtra { signature: Some(signature), ..NodeExtra::default() },
    );
    if created.is_some() {
        ctx.add_ref(import_path.to_string(), EdgeKind::Imports, anchor);
    }
}
