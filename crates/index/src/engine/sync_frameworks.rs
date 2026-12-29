#[derive(Debug, PartialEq, Eq)]
pub(super) enum SyncFrameworks {
    NotDetected,
    Detected(Vec<String>),
    Recorded(Vec<String>),
}
