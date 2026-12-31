use ::repo_state::VcsError;
use ::store::StoreError;
#[derive(Debug)]
pub enum OverlayError {
    Store(StoreError),
    Vcs(VcsError),
    NoRevision,
}
