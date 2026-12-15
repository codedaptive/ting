//! `HookAnswer`: what an explore gave the hook.

/// The explore answer the hook may inject: whether the tool answered with an error, and its first content text
/// (empty when it had none), with the worktree notice already in front of a non-error answer and, from a partial
/// folder, `PARTIAL_INDEX_SIGN` in front of a non-blank one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookAnswer {
    pub is_error: bool,
    pub text: String,
}
