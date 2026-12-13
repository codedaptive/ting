//! `GoQualification`: the package a Go reference is written through.

use resolve_go_packages::GoImport;

/// What `go_ref_qualification` reads (fork `GoQualification`, `src/resolution/name-matcher.ts:3074-3087`). All
/// `None` for a name written bare.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GoQualification {
    /// The qualifier written before the name: `http` in `http.Handler`.
    pub written: Option<String>,
    /// The file's import that binds `written`.
    pub imported: Option<GoImport>,
    /// For a call through a local that shadows an import: the import of the package its type is from.
    pub type_package: Option<GoImport>,
}
