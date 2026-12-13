//! `go_func_field_result_type`: what calling a Go struct's func-typed field gives.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_syntax::{go_normalize_type, go_result_text};
use resolve_go_types::GoTypeText;
use resolve_go_memo::GoMemo;
use crate::go_field_type_of::go_field_type_of;
use resolve_go_specs::GoTyped;

/// A func type's keyword before its parameters (fork lines 27308-27309).
static FUNC: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^func\s*\(").ok());

/// What calling the func-typed field `name` of a value of type `t` gives: result `result` of the func type the
/// struct declares the field with (fork `goFuncFieldResultType`, `src/resolution/name-matcher.ts:27301-27311`).
/// `None` for no such field, or one of another type.
pub(crate) fn go_func_field_result_type(
    t: &GoTypeText,
    name: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
    result: usize,
) -> GoTyped {
    let field = go_field_type_of(t, name, ctx, go, depth + 1)??;
    let func = FUNC.as_ref()?.find(&field.text)?;
    let text = go_result_text(&field.text[func.end() - 1..], result)?;
    Some(Some(GoTypeText { text: go_normalize_type(text), ..field }))
}
