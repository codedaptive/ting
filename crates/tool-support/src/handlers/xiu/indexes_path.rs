use crate::folder::{sparse_hold_of, SparseHold, SparseTop};
use ::ccvcslib::Vcs;
use ::shared::git::default_vcs;
use ::shared::{EntryKind, FileSource, GitignoreRules};
use ::source_files::{
    build_scope_ignore_with, is_source_file_with, load_scan_config_with, read_gitignore_patterns, would_index_all_with,
    IndexAnswer,
};
use std::path::Path;

pub const NOT_INDEXED: &str =
    "Ting does not index this file: it is ignored, excluded, or not in a language Ting parses.";

pub fn indexes_path(files: &dyn FileSource, root: &Path, top: &SparseTop, rel: &str) -> bool {
    indexes_path_with(&default_vcs(), files, root, top, rel)
}

pub(crate) fn indexes_path_with(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    root: &Path,
    top: &SparseTop,
    rel: &str,
) -> bool {
    if matches!(sparse_hold_of(vcs, top, rel), SparseHold::Unknown) {
        return false;
    }
    let config = load_scan_config_with(files, root);
    if !files.metadata(&root.join(rel)).is_ok_and(|metadata| metadata.kind == EntryKind::File) {
        return is_source_file_with(files, rel, Some(&config.overrides), Some(root))
            && !build_scope_ignore_with(vcs, files, root, &config, None).ignores(rel)
            && !nested_ignore(files, root, rel, &config.include);
    }
    would_index_all_with(vcs, files, root, &[rel], &config) == [IndexAnswer::Indexed]
}

fn nested_ignore(files: &dyn FileSource, root: &Path, rel: &str, include: &[String]) -> bool {
    if !include.is_empty() && GitignoreRules::from_lines(include).ignores(rel) {
        return false;
    }
    let mut folder = root.to_path_buf();
    let mut remaining = rel;
    while let Some((name, rest)) = remaining.split_once('/') {
        folder.push(name);
        let lines = read_gitignore_patterns(files, &folder.join(".gitignore"));
        if !lines.is_empty() && GitignoreRules::from_lines(&lines).ignores(rest) {
            return true;
        }
        remaining = rest;
    }
    false
}
