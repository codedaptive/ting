#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparingGraph {
    pub repository: String,
    pub branch: String,
    pub commit: String,
    pub parent: Option<String>,
    pub scope_digest: String,
}
