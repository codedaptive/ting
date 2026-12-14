//! Receiver for reference resolution.

mod match_receiver;

pub use match_receiver::match_receiver;

use resolve_base_model::types::ResolvedRef;
use resolve_language_api::Searches;

/// Try a dotted declaration first. A decided miss suppresses both weaker searches.
pub fn on_member(search: &Searches<'_>, split: Option<(&str, &str, bool)>, try_class: bool) -> Option<ResolvedRef> {
    if let Some((owner, method, true)) = split {
        if let Some(answer) = (search.typed)(owner, method) {
            return answer;
        }
    }
    if try_class {
        if let Some(found) = (search.class)() {
            return Some(found);
        }
    }
    let (owner, method, dotted) = split?;
    (search.guess)(owner, method, dotted)
}
