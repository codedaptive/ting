use std::cell::LazyCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::classify_discovered_path::classify_discovered_path;
use super::{vcs_changes_since, LayerScope, PendingChangeCounts};
use crate::Vcs;
use ::shared::FileRecord;
use ::source_files::{SourceStat, PROJECT_CONFIG_FILENAME};
use ::store::StoreError;

pub(crate) fn count_layer_changes(
    root: &Path,
    vcs: &dyn Vcs,
    layer: &LayerScope,
    records_of: &mut dyn FnMut(&[&str]) -> Result<Vec<FileRecord>, StoreError>,
    in_scope: &dyn Fn(&str) -> bool,
    left_out: &dyn Fn() -> HashSet<String>,
) -> Result<Option<PendingChangeCounts>, StoreError> {
    let on_disk = |path: &str| root.join(path).symlink_metadata().is_ok();
    let Ok(changes) = vcs_changes_since(vcs, root, &layer.recorded, &on_disk) else {
        return Ok(None);
    };
    let mut candidates = changes.targets;
    candidates.extend(changes.links);
    candidates.extend(layer.previous.iter().cloned());
    candidates.extend(layer.held.iter().cloned());
    let left_out = LazyCell::new(left_out);
    let scope_moved = candidates.iter().any(|path| {
        let name = path.rsplit('/').next().unwrap_or(path);
        name == ".gitignore" || name == PROJECT_CONFIG_FILENAME
    });
    let records = records_of(&candidates.iter().map(String::as_str).collect::<Vec<_>>())?;
    let by_path: HashMap<_, _> = records.iter().map(|file| (file.path.as_str(), file)).collect();
    let mut counts = PendingChangeCounts::default();
    for path in candidates {
        let record = by_path.get(path.as_str());
        if !on_disk(&path) && left_out.contains(&path) {
            continue;
        }
        let discovered = (record.is_some() && !scope_moved) || in_scope(&path);
        counts.include(classify_discovered_path(
            root,
            &path,
            record.map(|file| file.content_hash.as_str()),
            record.map(|file| {
                (SourceStat { size: file.size, modified_at: file.modified_at }, file.indexed_at)
            }),
            discovered,
        ));
    }
    Ok(Some(counts))
}
