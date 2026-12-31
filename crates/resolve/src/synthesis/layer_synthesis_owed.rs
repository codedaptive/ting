use std::collections::BTreeSet;

use super::has_synthesis_pattern;

pub fn layer_synthesis_owed(
    held: &BTreeSet<String>,
    unheld_inputs: &BTreeSet<String>,
    changed: &[(&str, Option<&str>)],
) -> bool {
    changed.iter().any(|&(path, content)| {
        !held.contains(path)
            && (unheld_inputs.contains(path)
                || content.is_some_and(|text| has_synthesis_pattern(path, text)))
    })
}
