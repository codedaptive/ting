//! Whether a named-path sync would index a root-relative path.

/// One path's reading against a root's scan settings: indexed (`InScope`), kept out by the root's scope matcher
/// (`Ignored`, `ScopeIgnore::ignores`), or a file discovery does not keep by its name (`NotIndexable`,
/// `is_source_file`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeVerdict {
    InScope,
    NotIndexable,
    Ignored,
}
