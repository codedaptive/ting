//! `ref_exists`: whether a ref names a revision in the checkout (fork diff.ts `refExists`).

use std::path::Path;

use ::ccvcslib::Vcs;

/// True when `name` resolves to a revision in the working copy at `root`. A name that does not resolve, or a
/// version-control failure, is false.
pub fn ref_exists(vcs: &dyn Vcs, root: &Path, name: &str) -> bool {
    matches!(vcs.resolve_revision(root, name), Ok(Some(_)))
}
