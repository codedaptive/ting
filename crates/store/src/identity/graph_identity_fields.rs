#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphIdentityFields {
    pub store_format: i32,
    pub extraction_version: u32,
    pub repository: String,
    pub commit: String,
    pub scope_digest: String,
    pub parent: Option<String>,
    pub outside_inputs_digest: String,
}
