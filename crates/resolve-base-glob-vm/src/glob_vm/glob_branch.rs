use super::GlobState;
use super::GlobStep;

#[derive(Clone)]
pub(super) struct GlobBranch<'a> {
    pub(super) state: GlobState,
    pub(super) todo: Vec<GlobStep<'a>>,
}
