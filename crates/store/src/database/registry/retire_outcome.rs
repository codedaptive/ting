use super::OwnLayerKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetireOutcome {
    Retired,
    Leased,
    NeededByJob,
    PinnedBy(OwnLayerKey),
    ParentOf(i64),
    BranchNewest { repository: String, branch: String },
    Current,
    RebuildGrace { until: i64 },
}
