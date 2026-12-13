//! `git_visible_files`: the files git shows for a root, scoped, plus the project's forced-in files.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::build_scope_ignore_with::build_scope_ignore_with;
use ccvcslib::Vcs;
use source_data::ScanSkipStats;
use source_data::UniquePaths;
use source_files_git::collect_git_files;
use source_files_git::is_ignored_by_enclosing_repo;
use source_files_git::list_git_ignored_directories;
use source_files_walk::collect_included_files;
use source_files_walk::count_unheld_ignored;
use source_model::collapse_ignored_listing;
use source_model::optional_rules;
use source_model::ScanConfig;
use source_model::ScopeIgnore;

/// The fork's `getGitVisibleFiles`: tracked files (git lists them whatever `.gitignore` says) and untracked-not-ignored
/// ones (git applies every level's `.gitignore` to those; embedded repos entered), filtered by `ScopeIgnore` (whose
/// root matcher reads the root's `.gitignore`, `info/exclude` and `core.excludesFile`) so the built-in defaults apply
/// to tracked files too and files inside an embedded repo answer to that repo's rules; then the files `include` forces
/// in, every listing asked of `vcs`. Listed paths with a `.git` part or a part that is `.ccting` or `.codegraph`,
/// starts with `.ccting-` or `.codegraph-`, or is the index folder `config.index_folder` names are left out (tracked
/// ones too). `None` when `vcs` does not know `root`, when the repo above `root` ignores it, or when a listing fails:
/// the caller walks the directory.
/// With `ignored`, adds the ignored paths the index does not hold to `ignored_paths` and `ignored_data`, counted as
/// the directory walk counts them, from the root repo's ignored listing (the one
/// `build_scope_ignore_with` already took), each embedded repo's ignored listing (its entries prefixed with the repo's
/// path) and the listed files `ScopeIgnore` drops, so ignored untracked paths inside an embedded repo or submodule
/// count as the walk counts them, with one split, the fork's own: there the walk also counts a path a root rule
/// matches, and git's listing applies that repo's own `info/exclude` and the `core.excludesFile` git resolves there,
/// while the walk reads the root's (the same file unless that repo sets its own). The fork's walk keeps the root's
/// rules inside a child (fork index.ts:2005-2135), and its git side judges the child by its own rules (fork :682-686,
/// :1155-1158).
pub(crate) fn git_visible_files(
    vcs: &dyn Vcs,
    root: &Path,
    config: &ScanConfig,
    ignored: Option<&mut ScanSkipStats>,
) -> Option<Vec<String>> {
    let top = vcs.working_copy_root(root).ok()?;
    // Compared canonically: git prints the real path, and `root` may reach it through a symlink.
    let same_root = fs::canonicalize(&top).ok() == fs::canonicalize(root).ok();
    if !same_root && is_ignored_by_enclosing_repo(vcs, root) {
        return None;
    }
    let include_ignored = optional_rules(&config.include_ignored);
    let (mut files, mut embedded_roots) = (UniquePaths::default(), Vec::new());
    let folder = &config.index_folder;
    collect_git_files(
        vcs,
        root,
        "",
        &mut files,
        &mut embedded_roots,
        include_ignored.as_ref(),
        folder,
    )?;
    let scope = build_scope_ignore_with(vcs, root, config, Some(&embedded_roots));
    let (kept, dropped): (Vec<String>, Vec<String>) = files.order.into_iter().partition(|file| !scope.ignores(file));
    let mut visible = UniquePaths::default();
    for file in kept.into_iter().chain(collect_included_files(root, config)) {
        visible.insert(file);
    }
    if let Some(stats) = ignored {
        let pruned = pruned_paths(vcs, root, &scope, &embedded_roots, &dropped, folder);
        count_unheld_ignored(root, &pruned, &visible.seen, folder, stats);
    }
    Some(visible.order)
}

/// The paths the scope prunes, in the walk's form: git's ignored listings (the root's, and each embedded root's with
/// its entries prefixed by that root) reduced to what the walk counts, and for each dropped file its topmost dropped
/// folder, else the file. Each listing is reduced on its own, so an ignored folder holding an opted-in embedded repo
/// keeps its entry. The listings give every ignored entry a trailing `/`, files too, so each path takes its form from
/// disk (a folder ends in `/`, a file does not) and one missing there is left out, as the walk leaves out a broken
/// symlink. A path inside a pruned folder is left out. The listings drop the index folders (`.ccting`, every
/// `.ccting-*`, `.codegraph`, every `.codegraph-*`, and `folder`).
fn pruned_paths(
    vcs: &dyn Vcs,
    root: &Path,
    scope: &ScopeIgnore,
    embedded_roots: &[String],
    dropped: &[String],
    folder: &str,
) -> BTreeSet<String> {
    let mut listed = collapse_ignored_listing(scope.ignored_directories(), folder);
    for rel in embedded_roots {
        listed.extend(embedded_listing(vcs, root, rel, folder));
    }
    let tops = dropped.iter().map(|file| {
        file.match_indices('/')
            .map(|(at, _)| &file[..=at])
            .find(|folder| scope.ignores(folder))
            .unwrap_or(file)
    });
    let on_disk: BTreeSet<String> = listed
        .iter()
        .map(String::as_str)
        .chain(tops)
        .filter_map(|path| {
            let path = path.trim_end_matches('/');
            let metadata = fs::metadata(root.join(path)).ok()?;
            Some(if metadata.is_dir() {
                format!("{path}/")
            } else {
                path.to_owned()
            })
        })
        .collect();
    on_disk
        .iter()
        .filter(|path| {
            !path
                .match_indices('/')
                .any(|(at, _)| at + 1 < path.len() && on_disk.contains(&path[..=at]))
        })
        .cloned()
        .collect()
}

/// The ignored listing of the embedded repo at `rel` (scan-root-relative, trailing `/`), reduced to what the walk
/// counts, each entry prefixed with `rel` so it is relative to the scan root.
fn embedded_listing(vcs: &dyn Vcs, root: &Path, rel: &str, folder: &str) -> Vec<String> {
    let entries = list_git_ignored_directories(vcs, &root.join(rel));
    collapse_ignored_listing(entries.iter().map(String::as_str), folder)
        .into_iter()
        .map(|entry| format!("{rel}{entry}"))
        .collect()
}
