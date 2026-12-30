use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use super::GitUnnamed;
use crate::discover::{count_unnamed, ignored_prefix, normalize_path, unnamed_twin, ScanConfig, ScanSkipStats, ScopeIgnore};
use ::shared::{EntryKind, FileSource};

pub(in crate::discover) fn count_git_unnamed(
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
    scope: &ScopeIgnore,
    unnamed: &[GitUnnamed],
    unnamed_held: &mut HashSet<(String, usize)>,
    stats: &mut ScanSkipStats,
) -> BTreeSet<String> {
    let mut dropped = BTreeSet::new();
    let mut pruned = HashSet::new();
    let mut parents = HashMap::new();
    for (position, GitUnnamed { parent, raw, entry }) in unnamed.iter().enumerate() {
        let directory = entry.kind == EntryKind::Directory;
        let slash = if directory { "/" } else { "" };
        let ignored = scope.ignores(&normalize_path(&format!("{parent}{}{slash}", entry.lossy_name)));
        if ignored && ignored_prefix(parent, |folder| scope.ignores(folder)) {
            dropped.insert(parent.clone());
            continue;
        }
        let (disk_count, indices) = parents.entry(parent).or_insert_with(|| {
            let paths = files.unnamed_paths(raw.parent().unwrap_or(root)).unwrap_or_default();
            (
                paths.len(),
                paths.into_iter().enumerate().map(|(i, (_, path))| (path, i)).collect::<HashMap<_, _>>(),
            )
        });
        let index = indices.get(raw).copied().unwrap_or(*disk_count + position);
        let key = (parent.clone(), index);
        if ignored {
            pruned.insert(key);
            continue;
        }
        if let Some((classification, _)) = unnamed_twin(Path::new(parent), index, entry) {
            count_unnamed(
                files,
                root,
                config,
                key,
                directory,
                classification.as_ref().map(|path| normalize_path(&path.to_string_lossy())).as_deref(),
                Some(raw),
                unnamed_held,
                stats,
            );
        }
    }
    let ignored = pruned.difference(unnamed_held).count();
    stats.ignored_paths += ignored;
    stats.ignored_data += ignored;
    dropped
}
