use ::store::StoreError;
use std::path::Path;

pub fn database_open_error(path: &Path, err: &StoreError) -> String {
    format!("Could not open the Ting database at {}: {err}.", path.display())
}
