#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncHold {
    Sync,
    Foreign,
    NotHeld,
    Wait,
}
