use super::overlay_error::OverlayError;
use ::repo_state::Revision;
use ::store::{StateRead, Store};

pub(super) fn base_revision(handle: &Store) -> Result<Revision, OverlayError> {
    let states = match handle
        .read_one_state(|_| Ok(()))
        .map_err(OverlayError::Store)?
    {
        StateRead::Read { states, .. } | StateRead::Unsettled { states } => states,
    };
    states
        .get(1)
        .and_then(|base| base.recorded_revision.clone())
        .filter(|revision| !revision.is_empty())
        .map(Revision)
        .ok_or(OverlayError::NoRevision)
}
