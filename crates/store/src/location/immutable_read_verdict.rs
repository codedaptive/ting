#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ImmutableRead {
    TingStore,
    OtherSqlite,
    NotADatabase,
    Unknown,
}
