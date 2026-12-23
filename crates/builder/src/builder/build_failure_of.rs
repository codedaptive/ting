use super::BuildFailure;
use ::index::ProjectIndexError;
use ::watch_sync::classify_store_error;

pub fn build_failure_of(error: &ProjectIndexError) -> BuildFailure {
    BuildFailure {
        message: classify_store_error(&error.error).message().to_owned(),
        warnings: error.warnings.clone(),
    }
}
