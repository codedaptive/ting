//! `unsettled_text`: the text answer of a read whose every try saw the index change.

use ::graph_api::LayerState;

use crate::{index_state_line, unsettled_state_completeness};
use tool_support_completeness::completeness_line;

/// The completeness line of `unsettled_state_completeness(states)` (`cut-short`, and `incomplete-index` when a layer
/// is not complete; SPEC-ting-server rules 46 and 56), a newline, then the `Index:` lines of `states` (the last states
/// seen), with no closing newline.
pub fn unsettled_text(states: &[LayerState]) -> String {
    format!("{}\n{}", completeness_line(&unsettled_state_completeness(states)), index_state_line(states))
}
