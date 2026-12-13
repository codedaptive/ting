//! `is_within_dir`: whether a directory is a scope or inside it (import-resolver.ts:673-676).

/// Whether the project-relative `dir` is `scope` or below it; every directory is within the root `""`.
pub(super) fn is_within_dir(dir: &str, scope: &str) -> bool {
    scope.is_empty()
        || dir
            .strip_prefix(scope)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
