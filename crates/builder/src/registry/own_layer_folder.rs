use std::path::Path;

use repo_state::{lineage_has_layers, Vcs};

pub(crate) fn own_layer_folder(vcs: &dyn Vcs, root: &Path) -> bool {
    lineage_has_layers(vcs, root)
}
