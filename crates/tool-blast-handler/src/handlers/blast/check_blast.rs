//! `check_blast`: a blast call's checks and git reads, done before its read of the index.

use super::{resolve_depth, BlastArgs, CheckedBlast};
use ::tool_support::queries_shared::{changed_files, ref_exists};
use std::path::Path;
use ccvcslib::Vcs;

/// The checks of the fork's `runBlast` (blast/index.ts), in its order: format, depth, base ref, diff. Each failure
/// is its guidance text as `Err`. The git reads (the base ref and the diff) happen here, outside the one-state read
/// of the index, since they read the checkout and not the index.
pub(crate) fn check_blast(vcs: &dyn Vcs, root: &Path, args: &BlastArgs) -> Result<CheckedBlast, String> {
    let format = match args.format.as_deref() {
        None | Some("text") => "text",
        Some("markdown") => "markdown",
        Some("json") => "json",
        Some(raw) => return Err(format!("✗ --format must be text, markdown or json, got \"{raw}\"")),
    };
    let depth = resolve_depth(args.depth.as_ref())?;
    // An unknown base may be caused by a shallow CI checkout.
    if let Some(base) = args.base.as_deref().filter(|base| !ref_exists(vcs, root, base)) {
        return Err(format!(
            "✗ base ref \"{base}\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`."
        ));
    }
    let Some(diff) = changed_files(vcs, root, args.base.as_deref()) else {
        return Err(format!("✗ could not read a diff in {} — is this a git repository?", root.display()));
    };
    Ok(CheckedBlast { format, depth, diff })
}
