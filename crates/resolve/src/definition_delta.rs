use std::collections::{BTreeSet, HashSet};

use crate::{pair_nodes, DefinitionChange};

pub fn definition_delta(changes: &[DefinitionChange]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for change in changes {
        let pairs = pair_nodes(&change.before, &change.after);
        for node in &change.before {
            if !pairs.contains_key(&node.id) {
                names.insert(node.name.clone());
            }
        }
        let paired: HashSet<_> = pairs.values().collect();
        for node in &change.after {
            if !paired.contains(&node.id) {
                names.insert(node.name.clone());
            }
        }
    }
    names
}
