//! `UnresolvedEvidence`: an unresolved reference by a guessed symbol's name.

/// The fork's `UnresolvedEvidence`: a reference the resolver could not bind, by the symbol's name, of `kind`, at
/// `path:line`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UnresolvedEvidence {
    pub name: String,
    pub kind: String,
    pub path: String,
    pub line: u32,
}
