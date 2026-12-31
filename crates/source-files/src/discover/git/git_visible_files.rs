use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use crate::file_access::{canonical_path, entry_kind_of};
use ::shared::{EntryKind, FileSource, FileSourceError};
use crate::discover::collapse_ignored_listing;
use super::{count_git_unnamed, GitFileScan};
use crate::discover::collect_git_files;
use crate::discover::collect_included_files_with;
use crate::discover::count_unheld_ignored;
use crate::discover::is_ignored_by_enclosing_repo;
use crate::discover::list_git_ignored_directories;
use crate::discover::optional_rules;
use crate::discover::UniquePaths;
use crate::discover::build_scope_ignore_listed;
use crate::discover::ScanConfig;
use crate::discover::ScanSkipStats;
use crate::discover::ScopeIgnore;
use ccvcslib::Vcs;

pub(in crate::discover) fn git_visible_files(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
    mut ignored: Option<&mut ScanSkipStats>,
) -> Option<Vec<String>> {
    let top = vcs.working_copy_root(root).ok()?;
    let same_root = canonical_path(files, &top) == canonical_path(files, root);
    if !same_root && is_ignored_by_enclosing_repo(vcs, root) {
        return None;
    }
    let include_ignored = optional_rules(&config.include_ignored);
    let (mut paths, mut embedded_roots) = (UniquePaths::default(), Vec::new());
    let mut unnamed = Vec::new();
    let folder = &config.index_folder;
    let mut scan = GitFileScan {
        vcs,
        files,
        include_ignored: include_ignored.as_ref(),
        folder,
        paths: &mut paths,
        unnamed: &mut unnamed,
        embedded_roots: &mut embedded_roots,
    };
    collect_git_files(&mut scan, root, "")?;
    let git_ignored_dirs = list_git_ignored_directories(vcs, root)?;
    let scope = build_scope_ignore_listed(vcs, files, root, config, Some(&embedded_roots), git_ignored_dirs);
    let mut listed = BTreeSet::new();
    if ignored.is_some() {
        listed = collapse_ignored_listing(scope.git_ignored_dirs.iter().map(String::as_str), folder);
        for rel in &embedded_roots {
            listed.extend(embedded_listing(vcs, root, rel, folder)?);
        }
    }
    let (kept, mut dropped): (Vec<String>, Vec<String>) = paths.order.into_iter().partition(|file| !scope.ignores(file));
    let mut visible = UniquePaths::default();
    let mut unnamed_held = HashSet::new();
    let included = collect_included_files_with(
        files,
        root,
        config,
        &scope,
        &mut unnamed_held,
        &mut visible.held,
        ignored.as_deref_mut(),
    );
    for file in kept.into_iter().chain(included) {
        visible.insert(file);
    }
    if let Some(stats) = ignored {
        dropped.extend(count_git_unnamed(files, root, config, &scope, &unnamed, &mut unnamed_held, stats));
        let pruned = pruned_paths(files, root, &scope, &listed, &dropped);
        count_unheld_ignored(files, root, &pruned, &visible.held, config, &mut unnamed_held, stats);
    }
    Some(visible.order)
}

fn pruned_paths(
    files: &dyn FileSource,
    root: &Path,
    scope: &ScopeIgnore,
    listed: &BTreeSet<String>,
    dropped: &[String],
) -> BTreeSet<String> {
    let tops = dropped.iter().map(|file| {
        file.match_indices('/').map(|(at, _)| &file[..=at]).find(|folder| scope.ignores(folder)).unwrap_or(file)
    });
    let on_disk: BTreeSet<String> = listed
        .iter()
        .map(String::as_str)
        .chain(tops)
        .filter_map(|path| {
            let path = path.trim_end_matches('/');
            match entry_kind_of(files, &root.join(path)) {
                Ok(EntryKind::Directory) => Some(format!("{path}/")),
                Ok(_) | Err(FileSourceError::NotAFile) => Some(path.to_owned()),
                Err(_) => None,
            }
        })
        .collect();
    on_disk
        .iter()
        .filter(|path| !path.match_indices('/').any(|(at, _)| at + 1 < path.len() && on_disk.contains(&path[..=at])))
        .cloned()
        .collect()
}

fn embedded_listing(vcs: &dyn Vcs, root: &Path, rel: &str, folder: &str) -> Option<Vec<String>> {
    let entries = list_git_ignored_directories(vcs, &root.join(rel))?;
    Some(
        collapse_ignored_listing(entries.iter().map(String::as_str), folder)
            .into_iter()
            .map(|entry| format!("{rel}{entry}"))
            .collect(),
    )
}
