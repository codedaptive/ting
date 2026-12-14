use super::BlockTarget;
use shared_model::{ExtractionResult, Severity};

/// An expression in tag markup and the scope (function, component or file node) that owns its calls. `row` and
/// `column` are where it starts in the file (the column in UTF-16 units); `text_column` is its start column in the
/// source `tag_expression_source` builds, where it sits on the same row.
#[derive(Clone, Debug, PartialEq)]
pub struct TagExpression {
    pub start_byte: usize,
    pub end_byte: usize,
    pub row: u32,
    pub column: u32,
    pub text_column: u32,
    pub scope_id: String,
}

// The fork's `tagExpressionAt` (cfml-extractor.ts).

/// The expression of `exprs` (sorted, as `tag_expression_source` leaves them) containing a position of the
/// synthesized source: by binary search, the last one starting at or before (`row`, `column`); the first when none
/// does. `None` only for an empty list.
fn tag_expression_at(exprs: &[TagExpression], row: u32, column: u32) -> Option<&TagExpression> {
    let (mut lo, mut hi, mut found) = (0usize, exprs.len(), 0usize);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let e = &exprs[mid];
        if e.row < row || (e.row == row && e.text_column <= column) {
            found = mid;
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    exprs.get(found)
}

impl BlockTarget<'_> {
    /// Takes the references of `result`, the extraction of `tag_expression_source`'s text: each goes to the scope
    /// whose expression contains it, with the file's path and language, its column moved back to the file's when it
    /// is on the expression's first line (only that line moved). Nodes are dropped: an expression declares nothing
    /// (`<cfset var x = …>` is a function local), so a closure written in one is part of its scope's code. Only
    /// genuine errors are kept: a broken expression is routine in hand-written markup, and an expressions-only
    /// source always earns the walker's "no symbols" warning.
    pub fn adopt_tag_expression_refs(&mut self, expressions: &[TagExpression], result: ExtractionResult) {
        for mut reference in result.unresolved_references {
            let row = reference.line.saturating_sub(1);
            let Some(expr) = tag_expression_at(expressions, row, reference.column) else {
                continue;
            };
            if row == expr.row {
                reference.column = (reference.column + expr.column).saturating_sub(expr.text_column);
            }
            reference.from_node_id.clone_from(&expr.scope_id);
            reference.file_path = Some(self.file_path.to_string());
            reference.language = Some(self.language);
            self.result.unresolved_references.push(reference);
        }
        let errors = result.errors.into_iter().filter(|e| e.severity == Severity::Error);
        self.result.errors.extend(errors);
    }
}
