//! `count_unheld_ignored`: add the ignored paths a scan leaves out, once the files it holds after all are taken off,
//! to the ignored counts.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use source_data::ScanSkipStats;
use source_model::skip_folder;

/// Adds the `pruned` entries (root-relative; a folder ends in `/`) the index does not hold to `stats.ignored_paths`
/// and to `stats.ignored_data`, since spec rule 46 counts every ignored path as data. A pruned path in `held` counts
/// nothing. A pruned folder that leads to a held file is not left out whole, so it counts nothing itself: its entries
/// are counted instead, each held file as 0, each folder leading to one the same way, and anything else as 1.
/// Symlinks are followed, each real folder once; broken ones, `.git` and the index folders `folder` names count
/// nothing.
pub fn count_unheld_ignored(
    root: &Path,
    pruned: &BTreeSet<String>,
    held: &HashSet<String>,
    folder: &str,
    stats: &mut ScanSkipStats,
) {
    if pruned.is_empty() {
        return;
    }
    let leading: HashSet<&str> = held
        .iter()
        .flat_map(|path| path.match_indices('/').map(move |(at, _)| &path[..=at]))
        .collect();
    let mut count = Count {
        root,
        held,
        leading,
        folder,
        visited: HashSet::new(),
        stats,
    };
    for rel in pruned {
        count.entry(rel);
    }
}

struct Count<'a> {
    root: &'a Path,
    held: &'a HashSet<String>,
    /// Every folder (trailing `/`) on the way to a held file.
    leading: HashSet<&'a str>,
    /// Names the index folders never entered.
    folder: &'a str,
    visited: HashSet<PathBuf>,
    stats: &'a mut ScanSkipStats,
}

impl Count<'_> {
    /// One path: nothing when held, its entries when it leads to a held file, else one ignored data path.
    fn entry(&mut self, rel: &str) {
        if !self.leading.contains(rel) {
            if !self.held.contains(rel) {
                self.stats.ignored_paths += 1;
                self.stats.ignored_data += 1;
            }
            return;
        }
        let dir = self.root.join(rel);
        let Ok(real) = fs::canonicalize(&dir) else {
            return;
        };
        if !self.visited.insert(real) {
            return;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if skip_folder(&name, self.folder) {
                continue;
            }
            // Symlinks are followed: a broken one is skipped.
            let Ok(metadata) = fs::metadata(entry.path()) else {
                continue;
            };
            let slash = if metadata.is_dir() { "/" } else { "" };
            self.entry(&format!("{rel}{name}{slash}"));
        }
    }
}
