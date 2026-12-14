//! The fork's `extractTagBased` (cfml-extractor.ts).

use super::{cfml_grammar, CfmlExtractor};
use ::shared_model::{ExtractionError, Severity};
use ::source_model::{parse_timeout_message, resolve_parse_budget_ms};
use ::source_files_limits::parse_within_budget;
use std::time::Duration;
use tree_sitter::{Parser, Tree};

impl CfmlExtractor<'_> {
    /// Legacy tag-based CFML: parsed with the cfml grammar and walked tag by tag from the file node (`walk_program`),
    /// then the tag expressions it recorded are extracted. A grammar the parser refuses gives the walker's own
    /// missing-parser code, `parser_error` ("cfml grammar not loaded"), so a grammar that failed to load is never
    /// stored as the file's index data (#2335). With a base `parse_timeout_ms` the parse is held to the fork's
    /// per-file budget (`resolve_parse_budget_ms` of the base and the source's length in UTF-16 units): a parse past
    /// it gives a `parse_error` "Parse timed out after {budget}ms" and no file node. Without one the parse is
    /// unbounded, and a parse that returns no tree gives a `parse_error`.
    pub(super) fn extract_tag_based(&mut self) {
        let mut parser = Parser::new();
        if parser.set_language(&cfml_grammar()).is_err() {
            return self.result.errors.push(error("cfml grammar not loaded", "parser_error"));
        }
        let tree = match self.parse(&mut parser) {
            Ok(tree) => tree,
            Err(parse_error) => return self.result.errors.push(parse_error),
        };
        let file_id = self.create_file_node();
        self.walk_program(tree.root_node(), &file_id);
        self.extract_tag_expressions();
    }

    /// The tree of the source, or the `parse_error` of a parse that ran past its budget or returned none.
    fn parse(&self, parser: &mut Parser) -> Result<Tree, ExtractionError> {
        let Some(base_ms) = self.parse_timeout_ms else {
            return parser.parse(self.source, None).ok_or_else(|| error("Failed to parse CFML source", "parse_error"));
        };
        // The fork's `this.source.length`: the length in UTF-16 units.
        let budget_ms = resolve_parse_budget_ms(base_ms, self.source.encode_utf16().count());
        parse_within_budget(parser, self.source, Duration::from_millis(u64::from(budget_ms)))
            .ok_or_else(|| error(&parse_timeout_message(budget_ms), "parse_error"))
    }
}

fn error(message: &str, code: &str) -> ExtractionError {
    ExtractionError {
        message: message.into(),
        file_path: None,
        line: None,
        column: None,
        severity: Severity::Error,
        code: Some(code.into()),
    }
}
