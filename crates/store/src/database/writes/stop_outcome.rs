#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopOutcome<T> {
    pub value: T,
    pub stopped: bool,
}
