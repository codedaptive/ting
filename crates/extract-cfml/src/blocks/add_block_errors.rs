//! The fork's `addBlockErrors` (cfml-extractor.ts, #2654).

use super::BlockTarget;
use ::shared_model::{ExtractionError, Severity};

impl BlockTarget<'_> {
    /// Records a delegated block's errors as the file's. The walker warns "parse produced no symbols … contributes
    /// nothing to the graph" (a `parse_error` warning) when a block's code has a syntax error and declares nothing,
    /// which a `<cfquery>` body never does, so any SQL its grammar cannot read earns it. That is about the block, not
    /// the file, whose symbols come from the tag walk: it becomes a `partial_parse` warning naming the block's tag
    /// (`tag_name`) and line, so the file is not reported as one that contributes nothing. Other errors pass
    /// through, their lines moved down `line_offset`.
    pub fn add_block_errors(&mut self, errors: Vec<ExtractionError>, line: u32, tag_name: &str, line_offset: u32) {
        for mut error in errors {
            if error.severity == Severity::Warning && error.code.as_deref() == Some("parse_error") {
                self.result.errors.push(ExtractionError {
                    message: format!(
                        "{}: <{tag_name}> at line {line} has a syntax error — the rest of the file is indexed, but calls inside that block may be missing from the graph",
                        self.file_path
                    ),
                    file_path: None,
                    line: Some(line),
                    column: None,
                    severity: Severity::Warning,
                    code: Some("partial_parse".into()),
                });
                continue;
            }
            error.line = error.line.map(|l| if l == 0 { l } else { l + line_offset });
            self.result.errors.push(error);
        }
    }
}
