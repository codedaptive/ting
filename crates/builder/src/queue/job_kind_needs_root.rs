use super::JobKind;

impl JobKind {
    pub fn needs_root(self) -> bool {
        match self {
            Self::Sync | Self::CatchUp | Self::WatchSync => true,
            Self::ColdBuild
            | Self::Seed
            | Self::Open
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
