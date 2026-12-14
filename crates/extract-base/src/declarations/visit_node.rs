//! The main declaration visitor: the custom hook first, then the declaration ladder
//! (f2b04c92 tree-sitter.ts:1498-1502, 1558-1577, 2036-2044).

use crate::declarations::dispatch_declaration;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::{DispatchOutcome, NativeWalker, HookCaptureFrame};
use crate::pascal::visit_pascal_node;

/// A hook that handles `node` consumed its subtree, so the subtree gets one capture-only scan that skips
/// the initializers the hook walked (they captured their own). A declining hook's frame is discarded. A Pascal
/// node the Pascal dispatch handles is not scanned: its walk captures its own (tree-sitter.ts:1619-1622).
pub(crate) fn dispatch_node(ctx: &mut NativeWalker, node: Node) {
    let extractor = ctx.extractor;
    ctx.hook_frames.push(HookCaptureFrame::default());
    let handled = extractor.hooks().visit_node(node, ctx);
    let frame = ctx.hook_frames.pop().unwrap_or_default();
    if handled {
        ctx.scan_fn_refs_skipping(node, 0, Some(&frame.walked));
        return;
    }
    if ctx.extractor.language() == Language::Pascal && visit_pascal_node(ctx, node) {
        return;
    }
    // A hook that visits a child does not own what the child's default dispatch walks, so enclosing hook
    // frames are set aside until this node's dispatch returns.
    let enclosing = std::mem::take(&mut ctx.hook_frames);
    match dispatch_declaration(ctx, node) {
        DispatchOutcome::ContinueChildren => ctx.visit_named_children(node),
        DispatchOutcome::Stop => {}
        DispatchOutcome::StopAfterCapture { walked } => {
            ctx.scan_fn_refs_skipping(node, 0, Some(&walked));
        }
    }
    ctx.hook_frames = enclosing;
}
