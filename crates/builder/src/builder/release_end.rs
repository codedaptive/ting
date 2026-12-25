#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ReleaseEnd {
    Closed,
    AfterOtherRelease,
    StillOpen,
    CloseFailed(String),
    Stopping,
}
