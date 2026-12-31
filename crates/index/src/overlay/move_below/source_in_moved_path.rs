use std::collections::BTreeSet;

pub(crate) fn source_in_moved_path(file: Option<String>, moved: &BTreeSet<String>) -> bool {
    file.is_none_or(|path| moved.contains(&path))
}
