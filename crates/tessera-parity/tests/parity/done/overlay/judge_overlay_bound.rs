//! Done 6 (a), second part: the overlay holds the changed paths only, and stays within half the base's size.
use std::collections::BTreeSet;

use crate::done::Assertion;

/// Assertion "6a2": PASS when the overlay db's files table holds exactly the added and modified paths of `changed`
/// (`(kind, path)`, kind `A`, `M` or `D`), its path tombstones exactly the deleted ones, and the overlay db's bytes
/// (page count times page size) are at most half the base db's (`overlay_bytes <= base_bytes / 2`, integer).
///
/// The bound: a copy of the base is at least the base's size, so half the base leaves a 2x margin under any copy.
/// An overlay holds the changed paths' rows (server spec rule 11; 4 of the drive's 200 files), the reference rows the
/// store copies for each key those files touch (crates/store/src/database/overlay/copy_base_key_groups.rs:21-40, by
/// design) and the schema's fixed pages; those all sit inside the byte bound, so the check bounds bytes rather than
/// counting rows. Measured at develop 6f46ff40c: 229376 of 675840 bytes (34%), about 1.47x under the bound.
pub fn judge_overlay_bound(
    changed: &[(char, String)],
    files: &[String],
    tombstones: &[String],
    base_bytes: u64,
    overlay_bytes: u64,
) -> Assertion {
    let paths_of = |kinds: &[char]| -> BTreeSet<&str> {
        changed.iter().filter(|(kind, _)| kinds.contains(kind)).map(|(_, path)| path.as_str()).collect()
    };
    let (written, deleted) = (paths_of(&['A', 'M']), paths_of(&['D']));
    let files: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    let tombstones: BTreeSet<&str> = tombstones.iter().map(String::as_str).collect();
    let bound = base_bytes / 2;
    Assertion {
        id: "6a2".into(),
        pass: files == written && tombstones == deleted && overlay_bytes <= bound,
        evidence: format!(
            "files {files:?} for added/modified {written:?}; tombstones {tombstones:?} for deleted {deleted:?}; \
             overlay {overlay_bytes} bytes, bound {bound} (half the base's {base_bytes})"
        ),
        owner: "sync".into(),
        site: "crates/index/src/overlay/build_overlay.rs:35".into(),
    }
}
