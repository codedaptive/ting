use std::collections::BTreeSet;

use crate::synthesis::LayerReach;

pub(crate) fn jsx_reach(importers: &BTreeSet<String>) -> LayerReach {
    LayerReach { files: importers.iter().cloned().collect(), nodes: Vec::new() }
}
