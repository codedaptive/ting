#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GraphKey {
    pub repository: String,
    pub commit: String,
    pub parent: Option<String>,
    pub scope_digest: String,
}
