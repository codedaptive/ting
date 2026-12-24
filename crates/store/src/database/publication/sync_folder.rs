use std::path::Path;

use crate::StoreError;

pub(super) fn sync_folder(_file: &Path) -> Result<(), StoreError> {
    #[cfg(unix)]
    {
        let folder = _file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        std::fs::File::open(folder)
            .and_then(|handle| handle.sync_all())
            .map_err(|e| crate::database::base::file_error::file_error(folder, e))?;
    }
    Ok(())
}
