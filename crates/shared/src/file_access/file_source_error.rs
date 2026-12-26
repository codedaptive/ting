#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileSourceError {
    NotFound,
    NotAFile,
    NotALink,
    NotADirectory,
    Io(String),
}
