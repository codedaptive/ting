//! Who owns a failed Done 11 requirement or a diagnostic: the report's Owner column.

/// The lane and file:line a row goes to. `Nobody` is for the by-review items, which name no code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XiuOwner {
    Symbol,
    Span,
    SymbolsIn,
    Changed,
    Reread,
    Registry,
    OrphanedBy,
    References,
    Reachable,
    ModulePath,
    Imports,
    InlineCheck,
    ParseCheck,
    Cli,
    Writes,
    IndexWrites,
    Nobody,
}
