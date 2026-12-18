use super::Engine;
use crate::builder::ProjectEnsureOutcome;
use ::server_core::protocol::building_note::building_note;
use std::path::Path;

impl Engine {
    pub fn open_pinned(&self, root: &Path) -> Result<(), String> {
        match self.registered_overlay_open(root, root, None, true) {
            Some(Some(note)) => return Err(note),
            Some(None) => return self.projects.open(root).map(drop),
            None => {}
        }
        let builder = self.builder.as_deref().ok_or_else(|| "The server has no index builder.".to_string())?;
        if let ProjectEnsureOutcome::Building { root: building } = builder.ensure(root, root) {
            return Err(building_note(&building));
        }
        if let Err(err) = self.projects.open(root) {
            builder.release(root);
            return Err(err);
        }
        Ok(())
    }
}
