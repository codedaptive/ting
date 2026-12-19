use std::path::PathBuf;

pub(super) enum CallReadiness {
    Ready,
    Building(PathBuf),
    CatchingUp(PathBuf),
}
