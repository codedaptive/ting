use std::path::Path;

pub(super) fn still_a_recorded_source(root: &Path, path: &str, has_record: bool) -> bool {
    has_record && ::source_files::is_source_file(path, None, Some(root))
}
