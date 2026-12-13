use super::GlobBranch;

pub(super) struct GlobSearch<'a> {
    pub(super) branch: GlobBranch<'a>,
    pub(super) choices: Vec<GlobBranch<'a>>,
    pub(super) assertion: Option<bool>,
    pub(super) failed: bool,
}
