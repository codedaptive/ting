//! `database_open_error`: the text of a refused index open.

use std::path::Path;

use ::store_kit::StoreError;

/// The fork's `DatabaseOpenError` for the database at `path`: "Could not open the Ting database at <path>:
/// <reason>.", the store's reason (`err`'s text) in place of SQLite's message, without its result code and hint.
pub(crate) fn database_open_error(path: &Path, err: StoreError) -> String {
    format!("Could not open the Ting database at {}: {err}.", path.display())
}
