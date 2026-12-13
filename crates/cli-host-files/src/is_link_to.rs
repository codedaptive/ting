//! `is_link_to`: whether a path is a symlink pointing at a given target.

use std::path::Path;

/// True when `link` is a symlink whose `read_link` is exactly `target`; false when `target` is None, or `link` is
/// missing, not a symlink (`read_link` fails on anything else) or points elsewhere.
pub(super) fn is_link_to(link: &Path, target: Option<&Path>) -> bool {
    target.is_some() && std::fs::read_link(link).ok().as_deref() == target
}
