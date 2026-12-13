//! `admit_error_text`: the reader's error text when store's `admit_existing` refuses a sidecar file.

use std::path::Path;

use store::location::AdmitError;

use search_sidecar::sidecar_not_utf8_text;
use search_sidecar::sidecar_opening_text;

/// The error text the reader returns when admitting the sidecar file at `path` failed with `err`. The path is passed
/// because `AdmitError` carries none, and both texts name the file.
pub(super) fn admit_error_text(path: &Path, err: AdmitError) -> String {
    match err {
        AdmitError::NotUtf8 => sidecar_not_utf8_text(path),
        AdmitError::Kit(err) => sidecar_opening_text(path, err),
    }
}
