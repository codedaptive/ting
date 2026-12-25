use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ColdStart {
    OwnLayer,
    AlreadyBuilt,
    Seed(PathBuf),
    Build,
}
