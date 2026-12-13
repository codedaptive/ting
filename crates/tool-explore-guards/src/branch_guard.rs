//! A condition the AST proves encloses a call site; no inferred graph edge or persistent state.
#[derive(Debug, PartialEq, Eq)]
pub struct BranchGuard {
    pub text: String,
    pub negated: bool,
}
