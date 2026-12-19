use std::time::SystemTime;

use super::FrameworkMemo;

type Markers = Vec<(String, Option<(SystemTime, u64)>)>;

pub(crate) fn memoized_framework_names(
    memo: &mut Option<FrameworkMemo>,
    files_key: u64,
    restat: impl FnOnce(&[String]) -> Markers,
    detect: impl FnOnce() -> (Vec<String>, Markers),
) -> Vec<String> {
    if let Some(cached) = memo.as_ref().filter(|entry| entry.files_key == files_key) {
        let paths: Vec<_> = cached.markers.iter().map(|(path, _)| path.clone()).collect();
        if restat(&paths) == cached.markers {
            return cached.names.clone();
        }
    }
    let (names, markers) = detect();
    *memo = Some(FrameworkMemo { files_key, names: names.clone(), markers });
    names
}
