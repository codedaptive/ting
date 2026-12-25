use super::StorageFile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageStep {
    pub step: String,
    pub files: Vec<StorageFile>,
    pub pins: Vec<(String, Vec<String>)>,
    pub unread: Vec<String>,
    pub peak: Option<u64>,
}
