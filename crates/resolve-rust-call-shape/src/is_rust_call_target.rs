//! `is_rust_call_target`: shape eligibility before exact ranking or fuzzy unique-survivor selection.

use crate::rust_call_shape_kind::RustCallShapeKind;
use resolve_receiver_words::shares_receiver_word;
use shared_model::Node;
use shared_model::NodeKind;

/// A bare call rejects methods; a chained call rejects free functions, and the tuple sentinel rejects all candidates.
/// Std-named methods additionally require `self`, `Self`, or a receiver sharing the owner's word. The caller supplies
/// the shared method-name classification; typed-owner std tables are a different policy.
pub fn is_rust_call_target(
    n: &Node,
    shape: Option<&RustCallShapeKind>,
    std_name: bool,
) -> bool {
    let Some(shape) = shape else {
        return true;
    };
    let receiver = match shape {
        RustCallShapeKind::Path => return true,
        RustCallShapeKind::Bare => return n.kind != NodeKind::Method,
        RustCallShapeKind::Chained(receiver) => receiver,
    };
    if receiver == "()" {
        return false;
    }
    if n.kind != NodeKind::Method {
        return n.kind != NodeKind::Function;
    }
    !std_name
        || matches!(receiver.as_str(), "self" | "Self")
        || (!receiver.is_empty() && shares_receiver_word(receiver, n))
}
