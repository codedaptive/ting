use std::collections::{BTreeSet, HashMap};

use super::base_move_plan::BaseMovePlan;
use super::files_still_to_do::files_still_to_do;
use super::layer_base_from::layer_base_from;
use super::overlay_error::OverlayError;
use super::returning_paths::returning_paths;
use ::shared::FileRecord;
use ::source_files::SourceStat;
use ::store::StoreError;

#[allow(clippy::too_many_arguments)]
pub(super) fn plan_base_move(
    own: &BTreeSet<String>,
    held: &BTreeSet<String>,
    recorded_base: Option<String>,
    recorded_head: Option<String>,
    base_changes: &mut dyn FnMut(Option<&str>) -> Result<BTreeSet<String>, OverlayError>,
    layer: &mut dyn FnMut(&str) -> Result<Option<FileRecord>, StoreError>,
    base: &mut dyn FnMut(&str) -> Result<Option<String>, StoreError>,
    disk_matches: &dyn Fn(&str, &str, Option<(SourceStat, i64)>) -> bool,
    disk_hash: &dyn Fn(&str) -> Option<String>,
) -> Result<BaseMovePlan, OverlayError> {
    let base_changed = base_changes(layer_base_from(recorded_base, recorded_head).as_deref())?;
    let touched: BTreeSet<String> = own.union(&base_changed).cloned().collect();
    let held_touched: BTreeSet<String> = touched.intersection(held).cloned().collect();
    let returning =
        returning_paths(&held_touched, layer, base, disk_matches).map_err(OverlayError::Store)?;
    let rest: Vec<String> = touched
        .into_iter()
        .filter(|path| returning.binary_search(path).is_err())
        .collect();
    let mut written = HashMap::new();
    for path in &rest {
        if let Some(record) = layer(path).map_err(OverlayError::Store)? {
            written.insert(path.clone(), record.content_hash);
        }
    }
    let reread = files_still_to_do(&rest, &written, disk_hash, false);
    Ok(BaseMovePlan { base_changed, reread, returning })
}
