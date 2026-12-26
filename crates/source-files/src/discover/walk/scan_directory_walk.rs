use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::is_unnamed_source_with::is_unnamed_source_with;
use super::pruned_scope::PrunedScope;
use super::read_unnamed_twins::read_unnamed_twins;
use super::scoped::Scoped;
use crate::discover::{
    build_default_ignore_with, collect_included_files_with, count_unheld_ignored, is_index_folder, optional_rules,
    read_gitignore_patterns, relative_path, tally_skip, ScanConfig, ScanSkipStats, UniquePaths,
};
use crate::file_access::{canonical_path, followed_kind};
use crate::is_source_file_with;
use ::shared::{EntryKind, FileSource, GitignoreRules, UnnamedEntry};
use ccvcslib::Vcs;

struct Walk<'a, 'progress, 'stats> {
    root: &'a Path,
    config: &'a ScanConfig,
    files: UniquePaths,
    visited: HashSet<PathBuf>,
    unnamed_held: HashSet<(String, usize)>,
    count: usize,
    on_progress: Option<&'progress mut dyn FnMut(usize, &str)>,
    stats: Option<&'stats mut ScanSkipStats>,
    pruned: PrunedScope,
}

pub(in crate::discover) fn scan_directory_walk(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
    on_progress: Option<&mut dyn FnMut(usize, &str)>,
    stats: Option<&mut ScanSkipStats>,
) -> Vec<String> {
    let mut base = vec![Scoped::Default(root.to_path_buf(), build_default_ignore_with(vcs, files, root))];
    if let Some(exclude) = optional_rules(&config.exclude) {
        base.push(Scoped::Rules(root.to_path_buf(), exclude));
    }
    let mut state = Walk {
        root,
        config,
        files: UniquePaths::default(),
        visited: HashSet::new(),
        unnamed_held: HashSet::new(),
        count: 0,
        on_progress,
        stats,
        pruned: PrunedScope::default(),
    };
    walk(files, root, &mut base, &mut state);
    let included = collect_included_files_with(
        files,
        root,
        config,
        &state.pruned,
        &mut state.unnamed_held,
        &mut state.files.seen,
        state.stats.as_deref_mut(),
    );
    for file in included {
        state.files.insert(file);
    }
    if let Some(stats) = state.stats {
        let ignored = state.pruned.unnamed.difference(&state.unnamed_held).count();
        stats.ignored_paths += ignored;
        stats.ignored_data += ignored;
        count_unheld_ignored(files, root, &state.pruned.named, &state.files.seen, config, &mut state.unnamed_held, stats);
    }
    state.files.order
}

fn walk(files: &dyn FileSource, dir: &Path, active: &mut Vec<Scoped>, state: &mut Walk<'_, '_, '_>) {
    let Some(real) = canonical_path(files, dir) else {
        return;
    };
    if !state.visited.insert(real) {
        return;
    }
    let depth = active.len();
    if dir != state.root {
        let lines = read_gitignore_patterns(files, &dir.join(".gitignore"));
        if !lines.is_empty() {
            active.push(Scoped::Rules(dir.to_path_buf(), GitignoreRules::from_lines(&lines)));
        }
    }
    walk_listing(files, dir, active, state);
    active.truncate(depth);
}

fn walk_listing(files: &dyn FileSource, dir: &Path, active: &mut Vec<Scoped>, state: &mut Walk<'_, '_, '_>) {
    let Ok(listing) = files.list_directory(dir) else {
        return;
    };
    walk_unnamed(files, dir, active, state, &listing.unnamed);
    for entry in listing.entries {
        let name = entry.name;
        if name == ".git" || is_index_folder(&name, &state.config.index_folder) {
            continue;
        }
        let path = dir.join(name);
        if let Some(kind) = followed_kind(files, &path, entry.kind) {
            walk_entry(files, &path, kind, active, state);
        }
    }
}

fn walk_unnamed(
    files: &dyn FileSource,
    dir: &Path,
    active: &[Scoped],
    state: &mut Walk<'_, '_, '_>,
    entries: &[UnnamedEntry],
) {
    let Some(stats) = state.stats.as_deref_mut().filter(|_| !entries.is_empty()) else {
        return;
    };
    for item in read_unnamed_twins(files, state.root, dir, entries) {
        let directory = item.kind == EntryKind::Directory;
        if Scoped::is_ignored(&item.path, directory, active) {
            state.pruned.unnamed.insert(item.key);
            continue;
        }
        match item.classification.as_deref() {
            None if !directory => stats.passed_over_data += 1,
            Some(path) if !directory && !is_unnamed_source_with(
                files, path, item.raw.as_deref(), Some(&state.config.overrides), Some(state.root),
            ) => {
                tally_skip(Some(stats), path);
            }
            _ if state.unnamed_held.insert(item.key) => stats.not_indexed_unnamed += 1,
            _ => {}
        }
    }
}

fn walk_entry(
    files: &dyn FileSource,
    full: &Path,
    kind: EntryKind,
    active: &mut Vec<Scoped>,
    state: &mut Walk<'_, '_, '_>,
) {
    let Some(rel) = relative_path(state.root, full) else {
        return;
    };
    let directory = kind == EntryKind::Directory;
    let rel = if directory { format!("{rel}/") } else { rel };
    if Scoped::is_ignored(full, directory, active) {
        if state.stats.is_some() {
            state.pruned.named.insert(rel);
        }
        return;
    }
    if !directory && !is_source_file_with(files, &rel, Some(&state.config.overrides), Some(state.root)) {
        tally_skip(state.stats.as_deref_mut(), &rel);
        return;
    }
    if directory {
        walk(files, full, active, state);
    } else {
        state.files.insert(rel.clone());
        state.count += 1;
        if let Some(progress) = state.on_progress.as_deref_mut() {
            progress(state.count, &rel);
        }
    }
}
