use std::collections::BTreeSet;

use ::resolve::synthesis::layer_synthesis_owed_by_base;

pub(super) fn base_owes_layer_synthesis(
    held: &BTreeSet<String>,
    unheld_inputs: &BTreeSet<String>,
    changed: &BTreeSet<String>,
    read: &dyn Fn(&str) -> Option<String>,
) -> bool {
    layer_synthesis_owed_by_base(held, unheld_inputs, changed, &|path| (None, read(path)))
}
