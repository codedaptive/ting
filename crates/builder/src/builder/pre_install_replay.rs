#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum PreInstallReplay {
    Job(String),
    Nothing,
    Lost(String),
}
