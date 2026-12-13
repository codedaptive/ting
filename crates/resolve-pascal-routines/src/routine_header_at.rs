//! `routine_header_at`: the line of the nearest routine header at or above a line.

use resolve_base_model::context::ResolutionContext;

use crate::pascal_headers::pascal_headers;
use resolve_pascal_outline::PascalMemo;

/// The line of the nearest routine header at column 0 at or above `line` (see `pascal_headers`), else `line` itself
/// (the fork's `routineHeaderAt`, pascal-scope.ts:235-245).
pub(crate) fn routine_header_at(path: &str, line: u32, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> u32 {
    pascal_headers(path, ctx, memo)
        .iter()
        .take_while(|h| h.line <= line)
        .filter(|h| h.routine)
        .last()
        .map_or(line, |h| h.line)
}
