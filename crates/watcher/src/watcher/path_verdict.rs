#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PathVerdict {
    Ignored,
    ScopeFile,
    NonSource,
    Source,
}
