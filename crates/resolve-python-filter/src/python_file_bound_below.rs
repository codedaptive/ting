//! `python_file_bound_below`: `python_bound_below` over a reference's file, read through the memo.

use std::sync::{Arc, PoisonError};

use resolve_name_memo::ExactNameMemo;
use crate::python_bound_below::python_bound_below;
use crate::python_memo_from_imports::python_memo_from_imports;
use crate::python_statement_starts::python_statement_starts;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// `python_bound_below` for `r`'s name in `func` (`None`: the module), over `r`'s file: its lines with comments and
/// docstrings blanked (`strip_comments_for_regex`, Python; fork `name-matcher.ts:4844-4848`), so a docstring's
/// `red = 1` binds nothing, their statement starts, and the file's `from` imports. The lines and starts are worked
/// out once per file and kept in `memo.python`, the imports through `python_memo_from_imports`; the file is read
/// through `memo`.
pub(crate) fn python_file_bound_below(
    r: &UnresolvedRef,
    func: Option<&Node>,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<i64> {
    let code = Arc::clone(
        memo.python.code.lock().unwrap_or_else(PoisonError::into_inner).entry(r.file_path.clone()).or_insert_with(|| {
            let file = memo.file(ctx, &r.file_path);
            let text = file.as_deref().map_or("", |f| f.text.as_str());
            let lines: Vec<String> = strip_comments_for_regex(text, CommentLang::Python)
                .split('\n')
                .map(|l| l.strip_suffix('\r').unwrap_or(l).to_owned())
                .collect();
            let starts = python_statement_starts(&lines);
            Arc::new((lines, starts))
        }),
    );
    let imports = python_memo_from_imports(&r.file_path, ctx, memo);
    python_bound_below(&r.reference_name, func, &code.0, &code.1, &imports)
}
