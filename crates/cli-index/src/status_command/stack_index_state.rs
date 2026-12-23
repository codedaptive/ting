use ::index::IndexState;
use ::store::{IndexCompletion, LayerState};

pub(super) fn stack_index_state(top: Option<IndexState>, states: &[LayerState]) -> Option<IndexState> {
    if top == Some(IndexState::Complete) && states.iter().skip(1).any(|s| s.completion != IndexCompletion::Complete) {
        return None;
    }
    top
}
