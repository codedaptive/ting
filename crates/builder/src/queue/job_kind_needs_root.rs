use super::JobKind;

impl JobKind {
    pub(crate) fn needs_root(self) -> bool {
        match self {
            Self::Open | Self::Sync | Self::CatchUp | Self::WatchSync | Self::ColdBuild | Self::Seed => true,
            Self::Teardown
            | Self::Recover
            | Self::Housekeeping
            | Self::MaintainCleanUp
            | Self::MaintainTruncateWal
            | Self::MaintainRemoveGone
            | Self::MaintainPins => false,
        }
    }
}
