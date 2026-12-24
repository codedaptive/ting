#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HeaderVerdict {
    ValidSqlite,
    InvalidSqlite,
    NoSqliteHeader,
}
