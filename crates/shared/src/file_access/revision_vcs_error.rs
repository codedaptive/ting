use crate::FileSourceError;

pub(crate) fn revision_vcs_error(error: impl std::fmt::Debug) -> FileSourceError {
    FileSourceError::Io(format!("{error:?}"))
}
