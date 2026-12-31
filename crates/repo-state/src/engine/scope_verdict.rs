#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeVerdict {
    InScope,
    NotIndexable,
    Ignored,
    LeftOut,
    SparseUnread,
}
