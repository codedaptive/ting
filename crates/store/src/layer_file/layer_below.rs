#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayerBelow {
    pub depth: u32,
    pub identity: String,
    pub commit: String,
    pub scope_digest: String,
}
