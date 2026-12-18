use std::path::Path;

use super::union_paths::union_paths;
use ::store::Store;

pub(super) fn held_or_recorded(handle: &Store, folder: &Path, recorded: Vec<String>) -> Vec<String> {
    match handle.held_paths() {
        Ok(held) => union_paths(recorded, held),
        Err(error) => {
            eprintln!(
                "[Ting] Could not read the paths the layer at {} holds ({error}); its sync looks at its recorded paths only.",
                folder.display()
            );
            recorded
        }
    }
}
