#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineageStep {
    pub repository: String,
    pub branch: String,
    pub parent: Option<String>,
    pub scope_digest: String,
}
