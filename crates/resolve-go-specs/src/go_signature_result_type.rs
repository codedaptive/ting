//! `go_signature_result_type`: one result type of a Go function or method node.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_go_syntax::{go_normalize_type, go_result_text};
use resolve_go_types::GoTypeText;
use resolve_go_memo::GoMemo;
use crate::go_type_params_at::go_type_params_at;

/// Result `result` (0-based) of the Go function or method `function`, read from its indexed signature
/// (`(params) results`) in its own file: `CardDo` of `(value int) CardDo`, `*Response` of `(ctx context.Context)
/// (*Response, error)`, `int` of `() (n int, err error)`. The signature leaves a generic function's `[T any]` out, so
/// the type parameters in scope at its declaration are kept with the result: `T` of `func Get[T any]() T` is no
/// package's type, while `Set[T]` is a `Set` (fork `goSignatureResultType`, `src/resolution/name-matcher.ts:
/// 27313-27328`). `None` for no such result.
pub fn go_signature_result_type(
    function: &Node,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    result: usize,
) -> Option<GoTypeText> {
    let text = go_result_text(function.signature.as_deref().unwrap_or(""), result)?;
    let file = &function.file_path;
    let params = go.scopes.index(ctx, file).and_then(|index| {
        let first = usize::try_from(function.start_line.saturating_sub(1)).ok();
        let at = first.and_then(|l| index.line_starts.get(l).copied()).unwrap_or(0);
        go_type_params_at(&index, file, at, ctx, go)
    });
    Some(GoTypeText { text: go_normalize_type(text), file: file.clone(), params })
}
