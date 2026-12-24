use crate::identity::RecordedIdentity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerIdentity {
    pub recorded: Option<RecordedIdentity>,
    pub content_revision: u64,
}
