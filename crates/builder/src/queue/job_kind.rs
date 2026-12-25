use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobKind {
    Sync,
    CatchUp,
    WatchSync,
    Seed,
    ColdBuild,
    Recover,
    Open,
    Teardown,
    Housekeeping,
    MaintainCleanUp,
    MaintainTruncateWal,
    MaintainRemoveGone,
    MaintainPins,
    PrepareGraph,
    BuildRootGraph,
}
