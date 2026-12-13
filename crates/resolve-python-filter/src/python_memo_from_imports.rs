//! `python_memo_from_imports`: a Python file's `from` imports, worked out once per resolver.

use std::collections::HashMap;
use std::sync::{Arc, PoisonError};

use resolve_name_memo::ExactNameMemo;
use crate::python_from_imports::python_from_imports;
use resolve_base_model::context::ResolutionContext;

/// `python_from_imports` of the file at `path` as read (`None`: empty), kept per file in `memo.python` (the fork's
/// `PY_IMPORTS`, `name-matcher.ts:4886`). The file is read through `memo`.
pub(crate) fn python_memo_from_imports(
    path: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<HashMap<String, String>> {
    Arc::clone(
        memo.python.from_imports.lock().unwrap_or_else(PoisonError::into_inner).entry(path.to_owned()).or_insert_with(
            || Arc::new(python_from_imports(memo.file(ctx, path).as_deref().map_or("", |f| f.text.as_str()))),
        ),
    )
}
