use super::Engine;
use ::builder::{gone_below, is_absent};
use std::path::Path;

impl Engine {
    pub(crate) fn gone_layer_base(&self, root: &Path) -> Option<String> {
        let state = self.state_dir.as_deref()?;
        let gone = if is_absent(root) { Some(root.display().to_string()) } else { gone_below(state, root) };
        gone.map(|folder| format!("{folder} is gone"))
    }
}
