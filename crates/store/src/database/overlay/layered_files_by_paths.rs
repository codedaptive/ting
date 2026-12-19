use ::shared::FileRecord;

use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn layered_files_by_paths(&self, paths: &[&str]) -> Result<Vec<FileRecord>, StoreError> {
        self.require_current_pin()?;
        let hidden = shadowed_paths(&self.overlay)?;
        let (overlay_paths, visible): (Vec<_>, Vec<_>) =
            paths.iter().copied().partition(|&path| hidden.contains(path));
        let mut files = self.base.files_by_paths(&visible)?;
        files.extend(self.overlay.files_by_paths(&overlay_paths)?);
        files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }
}
