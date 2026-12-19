use super::sorted_utf8_names::sorted_utf8_names;
use std::path::Path;

pub(crate) fn list_subdirectories(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    sorted_utf8_names(
        entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name()),
    )
}
