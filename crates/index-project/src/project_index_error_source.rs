//! `ProjectIndexError`'s original typed store cause.

use std::error::Error;

use crate::project_index_error::ProjectIndexError;

impl Error for ProjectIndexError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.error)
    }
}
