use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub(super) enum CallReadiness {
    Ready,
    Building(PathBuf),
    CatchingUp(PathBuf),
}
