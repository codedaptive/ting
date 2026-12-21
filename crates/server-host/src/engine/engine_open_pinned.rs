use super::{Engine, OverlayOpen};
use crate::builder::ProjectEnsureOutcome;
use crate::pinned_open::PinnedOpenFailure;
use ::server_core::protocol::building_note::building_note;
use std::path::Path;

impl Engine {
    pub fn open_pinned(&self, root: &Path) -> Result<(), PinnedOpenFailure> {
        match self.registered_overlay_open(root, root, None, true) {
            Some(OverlayOpen::Building(note)) => return Err(PinnedOpenFailure::Building(note)),
            Some(OverlayOpen::Failed(message)) => return Err(PinnedOpenFailure::Failed(message)),
            Some(OverlayOpen::Finished) => return self.projects.open(root).map(drop).map_err(PinnedOpenFailure::Failed),
            None => {}
        }
        let builder = self.builder.as_deref().ok_or_else(|| PinnedOpenFailure::Failed("The server has no index builder.".to_string()))?;
        match builder.ensure(root, root) {
            ProjectEnsureOutcome::Building { root } => return Err(PinnedOpenFailure::Building(building_note(&root))),
            ProjectEnsureOutcome::Failed { message } => return Err(PinnedOpenFailure::Failed(message)),
            ProjectEnsureOutcome::Ready { .. } | ProjectEnsureOutcome::None { .. } => {}
        }
        if let Err(err) = self.projects.open(root) {
            builder.release(root);
            return Err(PinnedOpenFailure::Failed(err));
        }
        Ok(())
    }
}
