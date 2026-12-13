//! `go_type_text_at`: a Go type written at a place in a file.

use resolve_base_model::context::ResolutionContext;

use resolve_go_scope::GoScopeIndex;
use resolve_go_syntax::go_normalize_type;
use resolve_go_types::GoTypeText;
use resolve_go_memo::GoMemo;
use crate::go_type_params_at::go_type_params_at;

/// The type `text` written at byte `at` of `file`, with the type parameters in scope there; at package level (no
/// `index`) none are (fork `goTypeTextAt`, `src/resolution/name-matcher.ts:27362-27365`).
pub fn go_type_text_at(
    text: &str,
    file: &str,
    at: usize,
    index: Option<&GoScopeIndex>,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> GoTypeText {
    GoTypeText {
        text: go_normalize_type(text),
        file: file.to_string(),
        params: index.and_then(|index| go_type_params_at(index, file, at, ctx, go)),
    }
}
