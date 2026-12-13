//! `ReasonKind`: the closed list of reasons an answer may be missing edges, and `DataFiles`, a count that is not one.

/// One reason an answer may be missing edges, or for `DataFiles` a count that is not one (SPEC-ting-server rule 46). Declared in rule 46's order, so
/// sorting by kind lists reasons the way the completeness line and object print them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReasonKind {
    /// References the resolver left unresolved under a name the answer asked about or passed through.
    Unresolved,
    /// An edge in the answer was bound by name only.
    NameOnly,
    /// The answer reached a symbol dynamic dispatch can reach.
    Dynamic,
    /// Files that could hold an edge are not in the index.
    NotIndexed,
    /// A file the answer used differs on disk from the index.
    Stale,
    /// A limit or a depth stopped the answer before it finished.
    CutShort,
    /// The index's last build or sync did not finish.
    IncompleteIndex,
    /// The answer read the index but its query did not run, so it holds no entries.
    NotRun,
    /// Not a reason (SPEC-ting-server rule 46): the informational count of data files and ignored paths, which never makes an answer
    /// incomplete and is never printed in text. Its detail holds the count.
    DataFiles,
}

impl ReasonKind {
    /// The kind as the JSON object's `kind` field writes it (SPEC-codegraph-server rule 45).
    pub fn as_str(self) -> &'static str {
        match self {
            ReasonKind::Unresolved => "unresolved",
            ReasonKind::NameOnly => "name-only",
            ReasonKind::Dynamic => "dynamic",
            ReasonKind::NotIndexed => "not-indexed",
            ReasonKind::Stale => "stale",
            ReasonKind::CutShort => "cut-short",
            ReasonKind::IncompleteIndex => "incomplete-index",
            ReasonKind::NotRun => "not-run",
            ReasonKind::DataFiles => "dataFiles",
        }
    }
}
