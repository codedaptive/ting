use std::fs;
use std::path::Path;

use crate::Vcs;
use ::source_files::{build_default_ignore, is_index_folder, DefaultIgnore};

pub fn root_has_fewer_files_than(vcs: &dyn Vcs, root: &Path, bound: usize) -> bool {
    if let Ok(files) = vcs.files(root) {
        return files.tracked.len() < bound;
    }
    let mut remaining = bound;
    bound > 0 && walk(root, "", &build_default_ignore(root), &mut remaining)
}

fn walk(dir: &Path, prefix: &str, ignore: &DefaultIgnore, remaining: &mut usize) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return true;
    };
    entries.flatten().all(|entry| {
        let Some((rel, folder)) = in_scope(&entry, prefix, ignore) else {
            return true;
        };
        if folder {
            return walk(&entry.path(), &rel, ignore, remaining);
        }
        *remaining -= 1;
        *remaining > 0
    })
}

fn in_scope(entry: &fs::DirEntry, prefix: &str, ignore: &DefaultIgnore) -> Option<(String, bool)> {
    let kind = entry.file_type().ok()?;
    if !kind.is_dir() && !kind.is_file() {
        return None;
    }
    let name = entry.file_name();
    let name = name.to_string_lossy();
    if name == ".git" || (kind.is_dir() && is_index_folder(&name, ".ccting")) {
        return None;
    }
    let mut rel = format!("{prefix}{name}");
    if kind.is_dir() {
        rel.push('/');
    }
    (!ignore.ignores(&rel)).then_some((rel, kind.is_dir()))
}
