use graph_data::LayerState;

/// The outcome of `Store::read_one_state` and `LayeredStore::read_one_state` (server spec rule 54). In both arms
/// `states` holds one `LayerState` per layer, top layer first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateRead<T> {
    /// The read's value, read wholly within `states`: on no layer did a write transaction commit, or a state key
    /// `LayerState` reads change, while it read.
    Read { value: T, states: Vec<LayerState> },
    /// Every one of `STATE_READ_TRIES` tries saw the stamps move while it read, so no value is returned: never rows
    /// of two states. `states` are the last ones seen; the caller answers `cut-short`, naming `STATE_READ_TRIES`,
    /// and also `incomplete-index` when a layer in `states` is incomplete (rules 46 and 56).
    Unsettled { states: Vec<LayerState> },
}

/// How many times `read_one_state` reads before it answers `StateRead::Unsettled`. Small because each retry is a
/// whole re-read, and a writer that commits faster than three reads is most likely mid-job, so the answer would most
/// likely be incomplete anyway.
pub const STATE_READ_TRIES: usize = 3;
