//! `indexes_path`: whether Tessera indexes a file, and the words for one it does not.

use tool_protocol::ProjectHandle;
use ::source_data::IndexAnswer;
use std::path::Path;

/// What the Xiu answers say of a file `indexes_path` rejects (server spec rule 35). The words cover each reason the
/// predicate can reject a file for, so they live beside it and change with it.
pub const NOT_INDEXED: &str =
    "Ting does not index this file: it is ignored, excluded, or not in a language Ting parses.";

/// True when Tessera would index the repo-relative `rel` under `root`; a file it would not index answers "not
/// indexed" in plain words rather than stale (server spec rule 35). This is the one not-indexed predicate the Xiu
/// answers consult.
///
/// For a regular file on disk, the answer is discovery's: `would_index` with the project's scan config
/// (`load_scan_config(root)`), so ignore rules, `exclude` patterns and custom extensions all count. That costs one
/// scan of the root per call; the callers ask about a file on disk only when the index holds no record for it, so the
/// scan runs only on that path. For a path with no regular file behind it, `would_index` answers `Missing` or
/// `NotAFile` and cannot say whether the file would be indexed, so the path itself is judged by the same config: it
/// is a source file by its name (`is_source_file` with the config's custom extensions, and for a Shopify theme's
/// `templates/` or `sections/` JSON file, by the theme folders under `root`), and the workspace scope
/// (`build_scope_ignore`: ignore files, git's ignored folders, `include` and `exclude`) does not drop it.
pub fn indexes_path(project: &dyn ProjectHandle, rel: &str) -> bool {
    let root = project.root();
    let sources = project.sources();
    let config = sources.load_scan_config(root);
    if sources.stat(&root.join(rel)).is_err() {
        return sources.is_source_file(root, rel, Some(&config.overrides))
            && !sources.build_scope_ignore(root, &config, None)(rel);
    }
    sources.would_index(root, Path::new(rel), &config) == IndexAnswer::Indexed
}
