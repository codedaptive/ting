#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ReleaseOutcome {
    Closed,
    WaitedForOther,
    StillOpen,
    CloseFailed(String),
}

impl ReleaseOutcome {
    pub(super) fn closed(&self) -> bool {
        matches!(self, ReleaseOutcome::Closed | ReleaseOutcome::CloseFailed(_))
    }
}
