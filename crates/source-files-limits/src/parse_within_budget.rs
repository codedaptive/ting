//! `parse_within_budget`: a tree-sitter parse that is given up when it runs too long.

use std::time::{Duration, Instant};

use tree_sitter::{ParseOptions, ParseState, Parser, Tree};

/// The fork's `parseWithinBudget`: `parser.parse(source)`, or `None` when it runs past `budget` (callers pass
/// `REQUEST_PARSE_BUDGET_MS` for a request-time parse, and the file's indexing budget,
/// `resolve_parse_budget_ms`, for the CFML tag-based parse). A parse on the request path, or one inside the indexing
/// process, cannot be killed the way a parse worker can, so it is cancelled instead: tree-sitter calls the progress
/// callback as it goes, and `true` stops the parse. The parser is reset after a cancelled parse, so the next one starts fresh.
pub fn parse_within_budget(parser: &mut Parser, source: &str, budget: Duration) -> Option<Tree> {
    let deadline = Instant::now() + budget;
    let bytes = source.as_bytes();
    let mut cancel = |_: &ParseState| Instant::now() > deadline;
    let mut read = |offset: usize, _| {
        if offset < bytes.len() {
            &bytes[offset..]
        } else {
            &[][..]
        }
    };
    let tree = parser.parse_with_options(
        &mut read,
        None,
        Some(ParseOptions::new().progress_callback(&mut cancel)),
    );
    if tree.is_none() {
        parser.reset();
    }
    tree
}
