use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use super::{memoized_framework_names, with_root_memo, FrameworkMemo};
use crate::index::{detect_framework_names_stamped, stat_markers, FrameworkView};

const MAX_MARKERS: usize = 200_000;
static MEMOS: LazyLock<Mutex<HashMap<PathBuf, FrameworkMemo>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn frameworks_detected_now(view: &FrameworkView<'_>, paths: &[String]) -> Option<Vec<String>> {
    let mut sorted: Vec<_> = paths.iter().map(String::as_str).collect();
    sorted.sort_unstable();
    let mut hasher = DefaultHasher::new();
    sorted.hash(&mut hasher);
    with_root_memo(&MEMOS, view.folder, MAX_MARKERS, |memo| {
        memoized_framework_names(
            memo,
            hasher.finish(),
            |p| stat_markers(view, p),
            || detect_framework_names_stamped(view, paths),
        )
    })
}
