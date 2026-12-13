//! `is_dart_locally_bound`: is a name bound by a Dart parameter or local at an offset?

use crate::file_scopes::file_scopes;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// Whether a parameter, local or local function `name` is bound at byte offset `at` of the source of the Dart file
/// at `file_path` (fork `isDartLocallyBound`, `dart-local-scope.ts:85-88`): one of its scopes (`file_scopes`) holds
/// `at`. There it hides a library name, an import prefix among them: `http.get(…)` with a parameter `http` calls the
/// parameter's. False for a file that cannot be read.
pub fn is_dart_locally_bound(
    file_path: &str,
    name: &str,
    at: usize,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    file_scopes(file_path, ctx, memo).is_some_and(|scopes| {
        scopes.names.get(name).is_some_and(|bound| bound.iter().any(|s| s.start <= at && at <= s.end))
    })
}
