use std::collections::BTreeSet;

use ::store::registry::RegistryState;

pub(super) fn recorded_lineage_folders(registry: &RegistryState, layered_projects: &[String]) -> BTreeSet<String> {
    registry.own_layers.iter().map(|layer| &layer.key.folder).chain(layered_projects).cloned().collect()
}
