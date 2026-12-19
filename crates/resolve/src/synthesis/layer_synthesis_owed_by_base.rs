use std::collections::BTreeSet;

use super::layer_synthesis_owed;

pub fn layer_synthesis_owed_by_base(
    held: &BTreeSet<String>,
    unheld_inputs: &BTreeSet<String>,
    changed: &[(&str, Option<&str>, Option<&str>)],
) -> bool {
    changed.iter().any(|&(path, before, after)| {
        layer_synthesis_owed(held, unheld_inputs, &[(path, before), (path, after)])
    })
}
