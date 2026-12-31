use std::collections::BTreeSet;
use std::path::Path;

use ::store::Store;

pub(super) fn read_held_paths(handle: &Store, folder: &Path) -> BTreeSet<String> {
    handle.held_paths().unwrap_or_else(|error| {
        eprintln!(
            "[Ting] Could not read the paths the layer at {} holds ({error}); its sync looks at its recorded paths only.",
            folder.display()
        );
        BTreeSet::new()
    })
}
