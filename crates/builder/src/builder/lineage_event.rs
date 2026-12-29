use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum LineageEvent {
    Same,
    Moved(Vec<PathBuf>),
    Unreadable,
}
