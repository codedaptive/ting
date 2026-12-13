//! Done 6 (a), first half: no copy of the base's index in the worktree's state.
use crate::done::Assertion;

use super::StateFile;

/// Assertion "6a1": PASS when the overlay's state folder holds no file whose content (sha256) equals a file of the
/// base's state folder, no search sidecar (a name starting `ccting-search`), and its db says `layer_kind` "overlay".
/// The evidence names the overlay's files, its kind, and the copies and sidecars found.
pub fn judge_no_copy(base: &[StateFile], overlay: &[StateFile], overlay_kind: &str) -> Assertion {
    let copies = names(overlay.iter().filter(|file| base.iter().any(|b| b.sha256 == file.sha256)));
    let sidecars = names(overlay.iter().filter(|file| file.name.starts_with("ccting-search")));
    Assertion {
        id: "6a1".into(),
        pass: copies.is_empty() && sidecars.is_empty() && overlay_kind == "overlay",
        evidence: format!(
            "overlay state [{}], layer_kind {overlay_kind:?}; copies of a base file [{}]; search sidecars [{}]",
            names(overlay.iter()).join(", "),
            copies.join(", "),
            sidecars.join(", ")
        ),
        owner: "sync".into(),
        site: "crates/index/src/overlay/build_overlay.rs:35".into(),
    }
}

fn names<'a>(files: impl Iterator<Item = &'a StateFile>) -> Vec<&'a str> {
    files.map(|file| file.name.as_str()).collect()
}
