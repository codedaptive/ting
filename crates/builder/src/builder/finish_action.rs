#[derive(Debug, PartialEq, Eq)]
pub(super) enum FinishRoute {
    Deadline,
    Cancelled,
    Requeue,
    Settle,
}
