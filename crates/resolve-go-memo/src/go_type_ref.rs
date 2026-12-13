//! `GoTypeRef`: a Go type the project declares, with its package's directory.

/// A Go type the project declares, with the directory of the package that declares it (fork `GoProjectType`,
/// `src/resolution/name-matcher.ts:26107-26110`, and the `{ name, pkgDir }` an alias or an embedding names,
/// `src/resolution/name-matcher.ts:25945, 25990`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoTypeRef {
    pub name: String,
    pub dir: String,
}
