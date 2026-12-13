//! `LibraryCx::with`.

use std::sync::PoisonError;

use crate::library_cx::LibraryCx;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

impl LibraryCx<'_> {
    /// Answer one question with `f`, holding the resolver's Dart library memos (`exact.dart`) for its length.
    pub fn with<T>(
        ctx: &dyn ResolutionContext,
        exact: &ExactNameMemo,
        f: impl FnOnce(&mut LibraryCx<'_>) -> T,
    ) -> T {
        let mut memo = exact.dart.libraries.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut LibraryCx { ctx, files: exact, memo: &mut memo })
    }
}
