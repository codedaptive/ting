use std::io::ErrorKind;
use std::path::Path;

use crate::VcsError;

pub(crate) fn read_scope_file(path: &Path) -> Result<Option<Vec<u8>>, VcsError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(VcsError::Failed(format!("{}: {error}", path.display()).into())),
    }
}
