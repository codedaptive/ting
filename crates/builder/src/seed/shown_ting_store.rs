use std::path::Path;

pub(crate) fn shown_ting_store(path: &Path) -> bool {
    ::store::location::judge_store_file(path).is_ting()
}
