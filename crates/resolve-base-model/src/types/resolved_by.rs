//! `ResolvedBy`: which strategy produced a resolution (the fork's `resolvedBy` strings).

/// How a reference was resolved. The text form is what edge metadata and the stats carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolvedBy {
    ExactMatch,
    Import,
    QualifiedName,
    Framework,
    Fuzzy,
    InstanceMethod,
    FilePath,
    FunctionRef,
}

impl ResolvedBy {
    /// The fork's text for the strategy (`exact-match`, `import`, ...).
    pub fn as_str(self) -> &'static str {
        match self {
            ResolvedBy::ExactMatch => "exact-match",
            ResolvedBy::Import => "import",
            ResolvedBy::QualifiedName => "qualified-name",
            ResolvedBy::Framework => "framework",
            ResolvedBy::Fuzzy => "fuzzy",
            ResolvedBy::InstanceMethod => "instance-method",
            ResolvedBy::FilePath => "file-path",
            ResolvedBy::FunctionRef => "function-ref",
        }
    }
}
