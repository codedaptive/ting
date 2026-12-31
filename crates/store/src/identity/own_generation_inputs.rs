#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnGenerationInputs {
    pub scope_digest: String,
    pub outside_inputs_digest: String,
    pub sparse_membership: Option<Vec<String>>,
}
