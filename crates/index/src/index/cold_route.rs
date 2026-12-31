#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColdRoute {
    Streamed,
    Discard,
    Flush,
    InMemory,
}
