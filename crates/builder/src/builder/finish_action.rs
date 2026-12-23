#[derive(Debug, PartialEq, Eq)]
pub(super) enum FinishRoute {
    Deadline,
    Requeue,
    Settle,
}
