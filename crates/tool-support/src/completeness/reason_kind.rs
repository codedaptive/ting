#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReasonKind {
    Unresolved,
    NameOnly,
    Dynamic,
    NotIndexed,
    Stale,
    CutShort,
    IncompleteIndex,
    NotRun,
}

impl ReasonKind {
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
        }
    }
}
