#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockHolder {
    Serving,
    Silent { pid: u32 },
    Stale { disproved_live: bool },
}
