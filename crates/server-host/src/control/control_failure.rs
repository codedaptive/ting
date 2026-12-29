#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlFailure {
    NotInitialized,
    NotInitializedWithUnreadLineage,
    Failed(String),
}
