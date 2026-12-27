//! Done 6 (a), second part: the overlay holds the changed paths only, and stays within half the base's size.
use std::collections::BTreeSet;

use super::BUILD_OVERLAY_SITE;
use crate::done::Assertion;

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
        site: BUILD_OVERLAY_SITE.into(),
    }
}
