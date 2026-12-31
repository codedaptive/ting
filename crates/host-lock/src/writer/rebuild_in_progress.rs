#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebuildInProgress {
    FirstBuild,
    OverFinishedIndex,
    NotReadInTime,
}
