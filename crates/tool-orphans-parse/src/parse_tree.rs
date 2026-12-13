//! `parse_tree`: a request-time tree-sitter parse with one extractor's grammar.

use std::time::Duration;

use extract_base::tree_sitter::LanguageExtractor;
use source_files_limits::parse_within_budget;
use source_model::REQUEST_PARSE_BUDGET_MS;
use tree_sitter::{Parser, Tree};

/// The parse of `source` with `extractor`'s grammar, or `None` when the grammar cannot be set on a parser or the
/// parse runs past the request-time budget (`REQUEST_PARSE_BUDGET_MS`).
pub(super) fn parse_tree(extractor: &dyn LanguageExtractor, source: &str) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(&extractor.grammar()).ok()?;
    parse_within_budget(&mut parser, source, Duration::from_millis(REQUEST_PARSE_BUDGET_MS))
}
