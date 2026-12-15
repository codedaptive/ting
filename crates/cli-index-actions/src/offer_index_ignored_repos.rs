//! The offer to index the nested git repositories a project's `.gitignore` keeps out of an empty build (fork
//! `codegraph.ts:559-635`, `offerIndexIgnoredRepos`).
//!
//! It has no unit tests because it needs real git repositories; the integration tests in
//! crates/tessera/tests/cli/ignored_repo_offer.rs cover it.

use cli_index_offers::offer_for_repos;
use cli_index_progress::LogStyle;
use index_data::IndexResult;
use ::cli_support_terminal::Glyphs;
use ::source_files_git::find_unindexed_ignored_repos;
use ::source_files::load_scan_config;
use std::io::{self, BufRead, Write};
use std::path::Path;

/// Names the gitignored nested repositories under `root` that its scan configuration does not opt in, and offers
/// to index them; with none, prints nothing and answers None. Callers make the offer only after a build that created
/// no nodes (fork `codegraph.ts:824`, `:972`). Detection returns no error. See `offer_for_repos` for the rest.
pub(crate) fn offer_index_ignored_repos(
    root: &Path, interactive: bool, style: LogStyle, reindex: &mut dyn FnMut(&mut dyn Write) -> io::Result<IndexResult>,
    input: &mut dyn BufRead, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<Option<IndexResult>> {
    let repos = find_unindexed_ignored_repos(root, &load_scan_config(root));
    if repos.is_empty() {
        return Ok(None);
    }
    offer_for_repos(root, &repos, interactive, style, reindex, input, g, out)
}
