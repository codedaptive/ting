//! `alias_and_base_url_candidates`: where a non-relative specifier can live under an alias map.

use super::alias_map::AliasMap;
use super::apply_aliases::apply_aliases;
use super::root_relative_candidate::root_relative_candidate;
use resolve_base_paths::join_path;

/// The targets of the most specific matching pattern, then the specifier read from `base_url` when the config declares
/// one, in the order tsc tries them. A baseUrl candidate that escapes the project is re-rooted against the project
/// root first; one that still leaves the project, or is the root itself, is dropped.
pub fn alias_and_base_url_candidates(import_path: &str, aliases: &AliasMap) -> Vec<String> {
    let mut out = apply_aliases(import_path, aliases);
    if aliases.declares_base_url {
        let joined = join_path(&aliases.base_url, import_path);
        if let Some(path) = root_relative_candidate(&joined, aliases.project_root.as_deref())
            .filter(|path| !path.is_empty())
        {
            out.push(path);
        }
    }
    out
}
