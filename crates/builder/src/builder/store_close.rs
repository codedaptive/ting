#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum StoreClose {
    Closed,
    StillOpen,
    CloseFailed(String),
}
