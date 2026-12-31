use std::path::Path;

use ::store::location::{sidecar_path, SQLITE_SIDE_SUFFIXES};

pub(super) fn kept_entry_message(kept: &Path) -> String {
    let mut entries = vec![kept.display().to_string()];
    entries.extend(
        SQLITE_SIDE_SUFFIXES
            .iter()
            .map(|side| sidecar_path(kept, side))
            .filter(|side| std::fs::symlink_metadata(side).is_ok())
            .map(|side| side.display().to_string()),
    );
    format!(
        "the rebuild does not build over {}: it is not shown to be Ting's index.\nIf you do not want it, move or delete it by hand.",
        entries.join(", ")
    )
}
