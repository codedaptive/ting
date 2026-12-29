use ::shared::FileSourceError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotRead {
    pub path: String,
    pub source: FileSourceError,
}
