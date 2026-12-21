use super::SettleOutcome;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoneTeardown {
    Present,
    Removed,
    Kept(SettleOutcome),
    LayerRemoved,
    LayerKept,
    NothingRegistered,
}
