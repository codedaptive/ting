use super::JobKind;

impl JobKind {
    pub(crate) fn needs_root(self) -> bool {
        match self {
            Self::Sync | Self::CatchUp | Self::WatchSync | Self::ColdBuild | Self::Seed => true,
            Self::Open
            | Self::Teardown
            | Self::Recover
            | Self::Housekeeping
            | Self::MaintainCleanUp
            | Self::MaintainTruncateWal
            | Self::MaintainRemoveGone
            | Self::MaintainPins => false,
        }
    }
}
