use ::store::{StateRead, StoreError};

use super::{stale_layer_answer, OneStateAnswer};
use crate::project::IndexedProject;

pub fn stale_layer_read_counted(
    project: &IndexedProject,
    judged: bool,
) -> Option<(StateRead<OneStateAnswer>, usize)> {
    if !project.has_base() {
        return None;
    }
    let store = project.graph().store();
    let Err(StoreError::StaleLayer { layer, .. }) = store.revision() else {
        return None;
    };
    let mut pending = 0;
    let outcome = store.read_one_state(|stack| {
        pending = stack.counts().map_or(0, |counts| counts.pending_references);
        Ok(())
    }).ok()?;
    let states = match outcome {
        StateRead::Read { states, .. } | StateRead::Unsettled { states } => states,
    };
    Some((stale_layer_answer(&layer, states, judged), pending))
}
