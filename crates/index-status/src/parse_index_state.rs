//! `parse_index_state`: the stored `index_state` value as an `IndexState`.

use crate::index_state::IndexState;

/// The fork's `getIndexState` (`4fdda779`, `src/index.ts`:2184-2189): exactly one of the four lowercase names, else
/// `None`.
pub fn parse_index_state(raw: Option<&str>) -> Option<IndexState> {
    match raw? {
        "indexing" => Some(IndexState::Indexing),
        "complete" => Some(IndexState::Complete),
        "partial" => Some(IndexState::Partial),
        "failed" => Some(IndexState::Failed),
        _ => None,
    }
}
