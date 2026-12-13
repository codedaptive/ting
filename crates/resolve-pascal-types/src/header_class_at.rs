//! `header_class_at`: the class the nearest routine header above a line names.

use resolve_base_model::context::ResolutionContext;

use resolve_pascal_routines::pascal_headers;
use resolve_pascal_outline::PascalMemo;

/// The class the nearest header at or above `line` names (`TFoo` under `procedure TFoo.Bar;`), or `None` when that
/// header is a free routine's or the unit's code resumes there (see `pascal_headers`) (the fork's `headerClassAt`,
/// pascal-scope.ts:291-333).
pub(crate) fn header_class_at(path: &str, line: u32, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<String> {
    let headers = pascal_headers(path, ctx, memo);
    let above = headers.partition_point(|h| h.line <= line);
    above.checked_sub(1).and_then(|at| headers[at].class_qn.clone())
}
