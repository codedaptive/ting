use std::collections::BTreeSet;

use ::repo_state::SparseNotRead;
use ::resolve::synthesis::layer_synthesis_owed_by_base;

pub(super) fn base_owes_layer_synthesis(
    held: &BTreeSet<String>,
    unheld_inputs: &BTreeSet<String>,
    changed: &BTreeSet<String>,
    read: &dyn Fn(&str) -> Result<Option<String>, SparseNotRead>,
) -> bool {
    changed.iter().any(|path| {
        if held.contains(path) {
            return false;
        }
        if unheld_inputs.contains(path) {
            return true;
        }
        match read(path) {
            Ok(after) => layer_synthesis_owed_by_base(held, unheld_inputs, &[(path, None, after.as_deref())]),
            Err(SparseNotRead) => true,
        }
    })
}
