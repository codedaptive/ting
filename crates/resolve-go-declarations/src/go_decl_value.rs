//! `GoDeclValue`: where the values a Go declaration gives its names start, and which one is this name's.

/// The fork's `GoDecl.value` (`src/resolution/name-matcher.ts:3334-3339`): the values a `:=`, or a `var` that writes
/// no type, gives its names start at `at` (past the `:=` or `=`), and this name is place `k` among the `n` it
/// declares: `out` is 1 of 2 in `in, out := &in.Items, &out.Items`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoDeclValue {
    pub at: usize,
    pub k: usize,
    pub n: usize,
}
