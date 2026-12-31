#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinnedOpenFailure {
    Building(String),
    Failed(String),
}
