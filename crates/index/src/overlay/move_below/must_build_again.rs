use std::collections::BTreeSet;

use ::store::location::DEFAULT_INDEX_DIR;
use ::watcher::is_scope_file;

pub(crate) fn must_build_again(
    moved: Option<&BTreeSet<String>>,
    recorded_parent_digest: Option<&str>,
    parent_digest_now: &str,
) -> bool {
    moved.is_none_or(|paths| paths.iter().any(|path| is_scope_file(path, DEFAULT_INDEX_DIR)))
        || recorded_parent_digest.is_some_and(|digest| digest != parent_digest_now)
}
