//! `ParenlessMode`: where a parenless Pascal name is written.

/// The mode a parenless name's braces open with (the fork's `Mode`, pascal-scope.ts:50; see the file comment there,
/// :6-17): a statement on its own (`call`), a name read in an expression (`read`), the value given to an event
/// (`ref`), a receiver or an indexed value (`recv`), or a chain's last link called with its arguments (`args`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParenlessMode {
    Call,
    Read,
    Ref,
    Recv,
    Args,
}
