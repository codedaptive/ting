use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ColdStart {
    AlreadyBuilt,
    Seed(PathBuf),
    Build,
}
