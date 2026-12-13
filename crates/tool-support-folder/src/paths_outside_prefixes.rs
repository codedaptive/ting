//! `paths_outside_prefixes`: how many repository paths a jj workspace's sparse prefixes leave out.

use std::path::Path;

/// How many of `paths` no prefix in `prefixes` holds. A prefix holds a path when it is `""` (the whole repository),
/// equals the path, or is a folder above it by whole components: `inside` holds `inside` and `inside/a.rs`, not
/// `insider/a.rs`. This is jj's sparse-pattern rule. With no prefixes, every path is outside.
pub(crate) fn paths_outside_prefixes<'a>(paths: impl IntoIterator<Item = &'a str>, prefixes: &[String]) -> usize {
    paths.into_iter().filter(|path| !prefixes.iter().any(|prefix| Path::new(path).starts_with(prefix))).count()
}
