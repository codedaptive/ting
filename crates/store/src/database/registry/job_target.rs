use super::OwnLayerKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobTarget {
    Branch { repository: String, branch: String, commit: String },
    Folder { key: OwnLayerKey, chain: Vec<String> },
}
