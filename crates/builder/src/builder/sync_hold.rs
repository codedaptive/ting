#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SyncHold {
    Sync { generation: u64 },
    Foreign,
    NotHeld,
    Wait,
}
