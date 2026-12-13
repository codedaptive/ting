//! `ImplementationsAnswer`: what either output format renders (fork 4fdda779 src/bin/codegraph.ts:2968-2998).

use super::collected_implementations::CollectedImplementations;

/// The symbol, depth, file filter outcome and collected groups of one `implementations` answer.
pub(super) struct ImplementationsAnswer<'a> {
    pub symbol: &'a str,
    pub depth: u32,
    pub file: Option<&'a str>,
    pub filtered_out: bool,
    pub note: Option<String>,
    pub collected: Vec<CollectedImplementations>,
}
