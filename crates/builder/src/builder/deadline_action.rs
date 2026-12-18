#[derive(Debug, PartialEq, Eq)]
pub(super) enum DeadlineVerdict {
    Running,
    Stop,
    End,
}
