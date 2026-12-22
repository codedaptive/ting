#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileSourceError {
    NotFound,
    NotAFile,
    NotADirectory,
    Io(String),
}
