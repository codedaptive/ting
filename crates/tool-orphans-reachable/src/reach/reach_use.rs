//! `ReachUse`: one `by` entry of a reach answer.
//!
//! A plain data type, so it has no test; the integration test crates/tessera/tests/tools/xiu_reachable.rs reads it
//! through `answer_reachable`.

/// One use that reaches the symbol, or the member or container a reached implementation names (server spec rule 60).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReachUse {
    /// The index node id of the innermost symbol holding the use; None for a use at file level.
    pub source: Option<String>,
    /// The file of the use.
    pub file: String,
    /// The line the index recorded, or the using symbol's first line when it recorded none.
    pub line: u32,
    /// `test`, `call` or `reference` (`use_kind`).
    pub kind: &'static str,
    /// Whether orphans' guess rule calls the use a guess (`is_guess`): a same-named symbol may own it.
    pub guess: bool,
}
