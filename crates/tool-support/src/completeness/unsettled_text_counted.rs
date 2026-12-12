use ::store::LayerState;

use super::{completeness_line, index_state_line, unsettled_state_completeness_counted};

pub fn unsettled_text_counted(states: &[LayerState], pending: usize) -> String {
    let judged = unsettled_state_completeness_counted(states, pending);
    format!("{}\n{}", completeness_line(&judged), index_state_line(states))
}
