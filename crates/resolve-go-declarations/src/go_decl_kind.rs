//! `GoDeclKind`: which construct declared a Go local name.

/// The fork's `GoDecl.kind` (`src/resolution/name-matcher.ts:3319-3326`): a statement's local, an `if` / `for` /
/// `switch` header's name, a `select` / `switch` case's name, or a function's receiver, parameter or result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoDeclKind {
    Local,
    Header,
    Case,
    Param,
}
