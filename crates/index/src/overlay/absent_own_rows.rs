use std::collections::BTreeSet;

use ::store::StoreError;

pub(super) fn absent_own_rows(
    held: &BTreeSet<String>,
    on_disk: &dyn Fn(&str) -> bool,
    has_row: &mut dyn FnMut(&str) -> Result<bool, StoreError>,
) -> Result<Vec<String>, StoreError> {
    let mut absent = Vec::new();
    for path in held {
        if !on_disk(path) && has_row(path)? {
            absent.push(path.clone());
        }
    }
    Ok(absent)
}
