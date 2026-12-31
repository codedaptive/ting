#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum HoldResult {
    Held,
    Opening,
    Rebuilding,
    Failed(String),
}
