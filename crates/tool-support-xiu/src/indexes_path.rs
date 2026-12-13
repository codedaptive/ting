//! `indexes_path`: whether Tessera indexes a file, and the words for one it does not.
//! It reads the project's config, ignore files and git, so it has no unit test. The ZITs prove it: the path-only
//! branch by `zit_xiu_imports_ignored_missing_rust`, `zit_xiu_imports_ignored_missing_python`,
//! `zit_xiu_imports_never_existing_unindexed` (crates/tool-parse-check/tests/parse_check/xiu_imports.rs) and
//! `zit_xiu_module_path_ignored_missing` (xiu_module_path.rs); the on-disk branch by `zit_xiu_imports_ignored_on_disk`,
//! `zit_xiu_module_path_ignored_on_disk` (tool-parse-check) and `zit_symbols_in_without_index_record` (tool-symbol).

use ::source_files::{build_scope_ignore, is_source_file, load_scan_config, would_index};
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
pub fn indexes_path(root: &Path, rel: &str) -> bool {
    let config = load_scan_config(root);
    if !root.join(rel).is_file() {
        return is_source_file(rel, Some(&config.overrides), Some(root))
            && !build_scope_ignore(root, &config, None).ignores(rel);
    }
    would_index(root, Path::new(rel), &config) == IndexAnswer::Indexed
}
