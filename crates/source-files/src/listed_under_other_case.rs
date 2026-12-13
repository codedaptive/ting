//! `listed_under_other_case`: whether a path the scan missed is a listed file under another spelling.
//! Tested by the integration tests in tests/would_index.rs (real folders, so no sibling unit test).

use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Whether some path in `listed` equal to `rel` ignoring ASCII case is the same file on disk as `rel`, as on a
/// case-insensitive volume. Both are root-relative under `root`. A linear pass: the caller reaches it only after the
/// exact lookup misses.
pub(crate) fn listed_under_other_case(root: &Path, rel: &str, listed: &HashSet<String>) -> bool {
    listed
        .iter()
        .filter(|path| path.eq_ignore_ascii_case(rel))
        .any(|path| same_file(&root.join(path), &root.join(rel)))
}

/// Same file identity: device and inode.
#[cfg(unix)]
fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (fs::metadata(a), fs::metadata(b)) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}

/// Same file identity: the same canonical path.
#[cfg(not(unix))]
fn same_file(a: &Path, b: &Path) -> bool {
    matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}
