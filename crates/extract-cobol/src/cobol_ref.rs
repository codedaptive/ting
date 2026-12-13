//! cobol.ts:86-101 `addRef`: a reference from a given node, positioned on `at`.

use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

/// A `kind` reference to `name` from node `from`, at `at`'s start; nothing when either is empty. The open paragraph
/// a COBOL reference comes from is not on the scope stack, and `add_ref` reads its source from the stack top, so
/// `from` is pushed for the one reference.
pub(crate) fn cobol_ref(ctx: &mut ExtractorContext, from: &str, name: &str, kind: EdgeKind, at: Node) {
    if from.is_empty() || name.is_empty() {
        return;
    }
    ctx.push_scope(from.to_owned());
    ctx.add_ref(name.to_owned(), kind, at);
    ctx.pop_scope();
}
