//! `index_state_value`: the stored `index_state` value of an `IndexState`.

use crate::index_state::IndexState;

/// The name the fork stores under `index_state` for `state` (`4fdda779`, `src/index.ts`:713, 922, 928, 937): the
/// inverse of the crate-private `parse_index_state`.
pub fn index_state_value(state: IndexState) -> &'static str {
    match state {
        IndexState::Indexing => "indexing",
        IndexState::Complete => "complete",
        IndexState::Partial => "partial",
        IndexState::Failed => "failed",
    }
}
