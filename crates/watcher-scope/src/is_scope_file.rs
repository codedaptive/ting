//! `is_scope_file`: the files whose edit changes the index's scope.
//! Lead allowance (small-files): the scope-file name constants sit beside `is_scope_file`, which defines the set, so
//! it, `EventFilter::classify` and `WatchState::handle_path` (`GIT_INFO_EXCLUDE`) read the names from one declaration.

use ::source_files::PROJECT_CONFIG_FILENAME;

use super::is_in_data_folder::is_in_data_folder;

/// The repository's local exclude file, root-relative: it feeds the scope although `.git/` is otherwise ignored.
pub const GIT_INFO_EXCLUDE: &str = ".git/info/exclude";
/// The project's config file, at the root.
pub(super) const CONFIG_FILE: &str = PROJECT_CONFIG_FILENAME;
/// The root `.gitignore`.
pub(super) const GITIGNORE: &str = ".gitignore";
/// The ending of a nested `<dir>/.gitignore`.
pub(super) const NESTED_GITIGNORE_SUFFIX: &str = "/.gitignore";

/// True for a root-relative, `/`-separated path naming a file the index's scope is built from: `.git/info/exclude`,
/// the root `ccting.json`, the root `.gitignore` and any nested `<dir>/.gitignore`. False for any path inside an
/// index data folder for the index kept in `folder` (`is_in_data_folder`; `.ccting/.gitignore` included): the
/// data folder is in no index's tree. Otherwise by name only: unlike `EventFilter::classify`, a nested `.gitignore`
/// under an ignored folder counts too, since a whole-tree reconcile it triggers is always right, only slower.
pub fn is_scope_file(rel: &str, folder: &str) -> bool {
    !is_in_data_folder(rel, folder)
        && (matches!(rel, GIT_INFO_EXCLUDE | CONFIG_FILE | GITIGNORE) || rel.ends_with(NESTED_GITIGNORE_SUFFIX))
}
