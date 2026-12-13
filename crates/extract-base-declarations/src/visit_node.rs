//! The main declaration visitor: the custom hook first, then the declaration ladder
//! (f2b04c92 tree-sitter.ts:1498-1502, 1558-1577, 2036-2044).

use crate::{dispatch_declaration, visit_in_cpp_brace_scope};
use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_context::{DispatchOutcome, ExtractorContext, HookCaptureFrame};
use extract_base_pascal::visit_pascal_node;

/// Nothing is visited once the context's cancel token is set. An error-recovered C++ file with a successful
/// brace scan is walked in brace scopes; others dispatch directly.
pub fn visit_node(ctx: &mut ExtractorContext, node: Node) {
    if ctx.cancel.is_set() {
        return;
    }
    stack_guard!();
    visit_in_cpp_brace_scope(ctx, node, |ctx| dispatch_node(ctx, node));
}

/// A hook that handles `node` consumed its subtree, so the subtree gets one capture-only scan that skips
/// the initializers the hook walked (they captured their own). A declining hook's frame is discarded. A Pascal
/// node the Pascal dispatch handles is not scanned: its walk captures its own (tree-sitter.ts:1619-1622).
fn dispatch_node(ctx: &mut ExtractorContext, node: Node) {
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
