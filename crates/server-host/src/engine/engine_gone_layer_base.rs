use super::Engine;
use crate::overlay::layer_bases;
use ::builder::registry::project_layer_of;
use ::shared::git::canonical_path;
use std::io::ErrorKind;
use std::path::Path;

impl Engine {
    pub(crate) fn gone_layer_base(&self, root: &Path) -> Option<String> {
        let state = self.state_dir.as_deref()?;
        for base in layer_bases(root, |at| project_layer_of(state, at)) {
            let base = canonical_path(&base);
            if std::fs::symlink_metadata(&base)
                .is_err_and(|err| matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory))
            {
                return Some(format!("{} is gone", base.display()));
            }
        }
        None
    }
}
