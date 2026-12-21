use super::build_failure::BuildFailure;
use ::index::ProjectIndexError;
use ::watch_sync::classify_store_error;

impl From<ProjectIndexError> for BuildFailure {
    fn from(error: ProjectIndexError) -> Self {
        Self {
            message: classify_store_error(&error.error).message().to_owned(),
            warnings: error.warnings,
        }
    }
}
