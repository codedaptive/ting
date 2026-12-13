//! `RustTargetPaths`: the target roots a manifest gives a `path` of their own.

/// The manifest's explicit lib, bin, example, test and bench paths as written, with backslashes changed to `/`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RustTargetPaths {
    pub lib: Option<String>,
    pub bins: Vec<String>,
    /// The `[[example]]`, `[[test]]` and `[[bench]]` paths in manifest order (fork 4fdda779).
    pub others: Vec<String>,
}
