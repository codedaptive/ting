use super::ProjectKind;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegisterOptions {
    pub common_dir: Option<String>,
    pub base: Option<String>,
    pub kind: Option<ProjectKind>,
}
