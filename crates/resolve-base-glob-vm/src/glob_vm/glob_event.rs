use super::GlobBranch;

pub(super) enum GlobEvent<'a> {
    Continue,
    Accepted,
    Rejected,
    Assert(GlobBranch<'a>, bool),
}
