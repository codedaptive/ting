use super::{build_failure_of, BuildFailure};
use ::index::ProjectIndexError;

impl From<ProjectIndexError> for BuildFailure {
    fn from(error: ProjectIndexError) -> Self {
        build_failure_of(&error)
    }
}
