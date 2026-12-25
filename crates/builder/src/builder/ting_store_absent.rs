use std::path::Path;

use crate::seed::store_files_in;
use ::store::location::{is_ting_store_file, KeptEntry, KeptReason, RemovalReport};

pub(super) fn ting_store_absent(index_dir: &Path) -> Option<RemovalReport> {
    let stores = store_files_in(index_dir).ok()?;
    if stores.iter().any(|path| is_ting_store_file(path)) {
        return None;
    }
    let kept = stores.into_iter().map(|path| KeptEntry { path, reason: KeptReason::Foreign }).collect();
    Some(RemovalReport { kept, ..RemovalReport::default() })
}
