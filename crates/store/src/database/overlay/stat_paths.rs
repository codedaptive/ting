use std::collections::BTreeSet;

use super::is_stat::is_stat;
use super::overlay_base::OverlayBase;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn stat_paths(overlay: &Store, base: &dyn OverlayBase) -> Result<BTreeSet<String>, StoreError> {
    let mut stat = BTreeSet::new();
    for file in overlay.all_files()? {
        if is_stat(overlay, base, &file)? {
            stat.insert(file.path);
        }
    }
    Ok(stat)
}
