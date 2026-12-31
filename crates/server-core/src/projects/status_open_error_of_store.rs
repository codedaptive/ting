use super::StatusOpenError;

impl StatusOpenError {
    pub fn of_store(message: String, err: &::store::StoreError) -> StatusOpenError {
        StatusOpenError {
            message,
            busy: err.is_busy(),
        }
    }
}
