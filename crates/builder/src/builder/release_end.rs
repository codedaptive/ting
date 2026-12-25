#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReleaseEnd {
    Closed,
    AfterOtherRelease,
    StillOpen,
    Stopping,
}
