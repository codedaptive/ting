//! `nearest_to_call`: of tied Dart members, the one nearest the call.

use resolve_rank::compute_path_proximity;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Of `found`, the one in the call's own file, else the one whose directory shares most with the call's, the first
/// of equals (the fork's tie-break in `dartStaticMember`, `name-matcher.ts:5903-5904`, and `dartMemberOf`,
/// `:6347-6348`). `None` only when `found` is empty.
pub(crate) fn nearest_to_call(found: Vec<Node>, r: &UnresolvedRef) -> Option<Node> {
    if let Some(at) = found.iter().position(|n| n.file_path == r.file_path) {
        return found.into_iter().nth(at);
    }
    found.into_iter().reduce(|a, b| {
        if compute_path_proximity(&r.file_path, &b.file_path) > compute_path_proximity(&r.file_path, &a.file_path) {
            b
        } else {
            a
        }
    })
}
