use ::server_core::projects::database_open_error;
use ::store::StoreError;
use std::path::Path;

pub(crate) fn own_layer_open_error(root: &Path, err: &StoreError) -> String {
    match err {
        StoreError::NoIndex { path } => database_open_error(path, err),
        _ => format!("Could not open the Ting database for {}: {err}.", root.display()),
    }
}
