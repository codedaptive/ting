//! `CppBraceScopes::close_of`: the fork's `closeOf`.

use super::CppBraceScopes;

impl CppBraceScopes {
    /// The offset of the `}` that closes the `{` at `open`. Only the tests read it: the fork's other reader is its
    /// wasm walker, which Ting does not have.
    #[cfg(test)]
    pub(crate) fn close_of(&self, open: usize) -> Option<usize> {
        self.closes.get(&open).copied()
    }
}
