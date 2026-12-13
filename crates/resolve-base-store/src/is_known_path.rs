//! `is_known_path`: the fork's `knownFiles` check in the resolver's `fileExists` (src/resolution/index.ts:1017-1019).

use std::collections::HashSet;

/// Whether `path` is in `known`, as written or, when it holds a `\`, with each `\` as `/` (index.ts:1018-1019: a
/// Windows-spelled candidate still matches the index's `/` keys). The set's own entries are taken as they are.
pub(super) fn is_known_path(known: &HashSet<String>, path: &str) -> bool {
    known.contains(path) || (path.contains('\\') && known.contains(&path.replace('\\', "/")))
}
