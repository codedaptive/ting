use std::collections::BTreeSet;

use ::store::{Store, StoreError};

pub(super) fn scope_changes(
    handle: &Store,
    walked: &BTreeSet<String>,
    holds: &dyn Fn(&str) -> bool,
) -> Result<Vec<String>, StoreError> {
    let merged: BTreeSet<String> = handle
        .all_files()?
        .into_iter()
        .map(|file| file.path)
        .collect();
    let brought_in = walked.difference(&merged);
    let put_out = merged.difference(walked).filter(|path| holds(path));
    Ok(brought_in
        .chain(put_out)
        .cloned()
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect())
}
