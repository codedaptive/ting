use super::StorageKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageFile {
    pub area: String,
    pub name: String,
    pub bytes: Option<u64>,
    pub kind: StorageKind,
}
