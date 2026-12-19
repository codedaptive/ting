#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultReason {
    JobDeadline,
    StatusDeadline,
    NotReady,
    Unreachable,
    Wedged,
    DeadProcess,
}
