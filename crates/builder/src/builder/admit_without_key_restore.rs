use std::path::Path;

use ::store::location::{admit_existing, AdmitError};
use ::store::StoreError;

const ADMIT_BUSY_TIMEOUT_SECS: f64 = 5.0;

pub(super) fn admit_without_key_restore(path: &Path) -> Result<(), StoreError> {
    match admit_existing(path, ADMIT_BUSY_TIMEOUT_SECS) {
        Ok(_) => Ok(()),
        Err(AdmitError::NotUtf8) => Err(StoreError::InvalidPath { path: path.to_path_buf() }),
        Err(AdmitError::Kit(error)) => Err(StoreError::Kit(error)),
    }
}
