//! `open_hold_search`: a project's search writer opened with its startup check.

use std::path::Path;

use ::store::Store;
use crate::check_search;
use crate::sink_warning;
use ::store::location::search_index_file_path;
use ::search::search::corpus::SearchWriter;

pub fn open_hold_search(
    store: &Store,
    db_path: &Path,
) -> (Option<SearchWriter>, Option<String>) {
    let created = !search_index_file_path(db_path).exists();
    let mut writer = match SearchWriter::open(db_path) {
        Ok(writer) => writer,
        Err(err) => return (None, Some(sink_warning("open", &err))),
    };
    let warning = check_search(store, &mut writer, created);
    (Some(writer), warning)
}
