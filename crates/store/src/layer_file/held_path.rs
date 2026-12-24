#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HeldPath {
    pub path: String,
    pub blob_id: Option<String>,
}
