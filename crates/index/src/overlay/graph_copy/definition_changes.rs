use std::collections::BTreeSet;

use ::resolve::DefinitionChange;
use ::shared::Node;

pub(super) fn definition_changes(
    paths: &BTreeSet<String>,
    before: &dyn Fn(&str) -> Vec<Node>,
    after: &dyn Fn(&str) -> Vec<Node>,
) -> Vec<DefinitionChange> {
    paths
        .iter()
        .map(|path| DefinitionChange { path: path.clone(), before: before(path), after: after(path), before_text: None })
        .collect()
}
