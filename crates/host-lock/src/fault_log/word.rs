use super::FaultReason;

impl FaultReason {
    pub fn word(self) -> &'static str {
        match self {
            Self::JobDeadline => "job-deadline",
            Self::StatusDeadline => "status-deadline",
            Self::NotReady => "not-ready",
            Self::Unreachable => "unreachable",
            Self::Wedged => "wedged",
            Self::DeadProcess => "dead-process",
        }
    }
}
