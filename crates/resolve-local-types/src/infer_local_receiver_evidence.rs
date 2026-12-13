//! `infer_local_receiver_evidence`: a receiver's type, read from its declaration, with the line that supplied it.

use crate::infer_local_receiver_reading::infer_local_receiver_reading;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The normalized type and 1-based line `infer_local_receiver_reading` finds for the receiver, in the same languages
/// (Swift, Rust, Python, the JS family, Objective-C, CFML, CFScript, Dart, Lua, Luau, Go, Pascal, PHP, C# and Ruby).
/// The evidence line lets Rust discard a declaration hidden by the binding its exclusive reader found.
pub fn infer_local_receiver_evidence(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<(String, usize)> {
    infer_local_receiver_reading(receiver, r, ctx).map(|(name, line, _)| (name, line))
}
