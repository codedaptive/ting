use super::layered_store::LayeredStore;
use super::shadowed_paths::shadowed_paths;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn layered_file_paths(&self) -> Result<Vec<String>, StoreError> {
        self.require_current_pin()?;
        let hidden = shadowed_paths(&self.overlay)?;
        let mut paths = self.base.file_paths()?;
        paths.retain(|path| !hidden.contains(path));
        paths.extend(self.overlay.file_paths()?);
        paths.sort_unstable();
        Ok(paths)
    }
}
