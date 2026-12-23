use crate::Revision;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequiredStep {
    pub branch: Option<String>,
    pub commit: Revision,
}
