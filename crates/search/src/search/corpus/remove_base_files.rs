use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use ::store::location::{search_base_path, search_tier_suffix};

pub(super) fn remove_base_files(sidecar: &Path, keep: Option<i64>) {
    let Some(dir) = sidecar.parent() else {
        return;
    };
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let kept = keep.map(|generation| search_base_path(sidecar, generation));
    for entry in entries.flatten() {
        let base = base_file_of(sidecar, &entry.file_name());
        if base.is_some() && base != kept {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn base_file_of(sidecar: &Path, name: &OsStr) -> Option<PathBuf> {
    let name = name.to_str()?;
    name.char_indices()
        .map(|(start, ch)| sidecar.with_file_name(&name[..start + ch.len_utf8()]))
        .find(|prefix| {
            search_tier_suffix(sidecar, prefix).is_some_and(|tier| tier.starts_with("-base-"))
        })
}
