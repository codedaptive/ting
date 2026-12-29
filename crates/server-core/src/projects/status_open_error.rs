#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusOpenError {
    pub message: String,
    pub busy: bool,
}
