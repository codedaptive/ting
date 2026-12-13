//! `SuspectFlag`: why a name-only call edge may be bound to the wrong target (fork `SuspectFlag`).

/// One reason an edge is suspect. Declared in the fork's `FLAG_ORDER`, so the derived `Ord` is that order and a flag
/// list read from a sorted set comes out in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SuspectFlag {
    /// The target's name is a standard-library method name in its language.
    StdCollision,
    /// Caller and target sit in different known modules and the caller's file does not import the target's.
    MissingImport,
    /// More than one function or method of the target's name and language exists.
    SeveralDefinitions,
    /// The edge's confidence is below 0.8.
    LowConfidence,
}

impl SuspectFlag {
    /// The fork's `FLAG_WEIGHT`, std-collision highest. Weights add, so missing-import plus several-definitions (5)
    /// outranks std-collision alone (4).
    pub fn weight(self) -> u32 {
        match self {
            SuspectFlag::StdCollision => 4,
            SuspectFlag::MissingImport => 3,
            SuspectFlag::SeveralDefinitions => 2,
            SuspectFlag::LowConfidence => 1,
        }
    }
}

impl SuspectFlag {
    /// The fork's flag string, as the text and JSON reports print it.
    pub fn as_str(self) -> &'static str {
        match self {
            SuspectFlag::StdCollision => "std-collision",
            SuspectFlag::MissingImport => "missing-import",
            SuspectFlag::SeveralDefinitions => "several-definitions",
            SuspectFlag::LowConfidence => "low-confidence",
        }
    }
}
