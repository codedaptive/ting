use std::collections::BTreeSet;

use super::has_synthesis_pattern;

pub fn layer_synthesis_owed_by_base(
    held: &BTreeSet<String>,
    unheld_inputs: &BTreeSet<String>,
    changed: &BTreeSet<String>,
    read: &dyn Fn(&str) -> (Option<String>, Option<String>),
) -> bool {
    changed.iter().any(|path| {
        if held.contains(path) {
            return false;
        }
        if unheld_inputs.contains(path) {
            return true;
        }
        let (before, after) = read(path);
        [before, after]
            .iter()
            .flatten()
            .any(|text| has_synthesis_pattern(path, text))
    })
}
