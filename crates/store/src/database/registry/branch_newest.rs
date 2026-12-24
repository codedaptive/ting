#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchNewest {
    pub repository: String,
    pub branch: String,
    pub parent: Option<String>,
    pub scope_digest: String,
    pub identity: String,
}
