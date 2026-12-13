//! The catch-up jobs on one root the builder has recorded as ended, and how each ended, read from its job log.
//! No sibling test: test support for the CLI integration tests, which prove it by waiting through
//! it (`wait_for_catch_up`).

use std::path::Path;

use ::shared_paths::canonical_path;

/// Every catch-up end the builder recorded for `root` in `<state>/builder.log`, oldest first
/// (`crates/builder/src/builder/format_job_line.rs`). A line ending ` job end catch-up <root key> ok` gives `Ok(())`;
/// a line holding ` job end catch-up <root key> failed: ` gives `Err` with the text after `failed: `. The `ok` anchor
/// and the space before `failed:` keep a root whose key is a prefix of another root's from matching that root's lines.
/// The root key is `root`'s canonical path, as the builder spells the roots it holds
/// (`crates/builder/src/builder/root_key.rs`): on macOS a temporary folder's key starts `/private/var/`. A missing log
/// gives no ends.
pub(crate) fn catch_up_ends(state: &Path, root: &Path) -> Vec<Result<(), String>> {
    let end = format!(" job end catch-up {}", canonical_path(root).to_string_lossy());
    let ok = format!("{end} ok");
    let failed = format!("{end} failed: ");
    std::fs::read_to_string(state.join("builder.log"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            if line.ends_with(&ok) {
                return Some(Ok(()));
            }
            line.split_once(&failed).map(|(_, reason)| Err(reason.to_string()))
        })
        .collect()
}
