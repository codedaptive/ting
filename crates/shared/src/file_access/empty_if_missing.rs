use crate::FileSourceError;

pub fn empty_if_missing<T: Default>(result: Result<T, FileSourceError>) -> Result<T, FileSourceError> {
    match result {
        Err(FileSourceError::NotFound | FileSourceError::NotADirectory) => Ok(T::default()),
        other => other,
    }
}
