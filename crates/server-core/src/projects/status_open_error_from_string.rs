use super::StatusOpenError;

impl From<String> for StatusOpenError {
    fn from(message: String) -> Self {
        Self { message, busy: false }
    }
}
