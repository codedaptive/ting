//! Whether one path is another or lies below it.

use std::path::Path;

/// True when `child` is `parent` or below it, compared whole component by component (both should be in the
/// same canonical form), so `/x/workspace-sibling` is not below `/x/workspace`.
pub fn is_same_or_below(parent: &Path, child: &Path) -> bool {
    child.starts_with(parent)
}
