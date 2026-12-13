//! `close_index_state`: the pair that marks a killed full index complete after the sync that recovered it.

use ::store::Store;
use index_status::index_state_value;
use index_status::{parse_index_state, IndexState, INDEX_STATE_KEY};

/// The fork's sync repair (`4fdda779`, `src/index.ts`:1866-1868): when the stored `INDEX_STATE_KEY` reads as
/// `IndexState::Indexing`, the marker a killed full index leaves, returns the pair that sets it to
/// `IndexState::Complete`, for the finishing write of a whole-tree sync that owns its job (`finish_sync`) or of a
/// fold that reconciled the whole tree (`fold_stamp`). Any other or absent state, or a read error, gives `None` and
/// the state is left as it is.
pub fn close_index_state(store: &Store) -> Option<(&'static str, &'static str)> {
    let raw = store.metadata(INDEX_STATE_KEY).ok()?;
    (parse_index_state(raw.as_deref()) == Some(IndexState::Indexing))
        .then(|| (INDEX_STATE_KEY, index_state_value(IndexState::Complete)))
}
