use super::FrameworkMemo;
use crate::index::MarkerStamp;

type Markers = Vec<(String, MarkerStamp)>;

pub(crate) fn memoized_framework_names(
    memo: &mut Option<FrameworkMemo>,
    files_key: u64,
    restat: impl FnOnce(&[String]) -> Markers,
    detect: impl FnOnce() -> Option<(Vec<String>, Markers)>,
) -> Option<Vec<String>> {
    if let Some(cached) = memo.as_ref().filter(|entry| entry.files_key == files_key) {
        let paths: Vec<_> = cached.markers.iter().map(|(path, _)| path.clone()).collect();
        if restat(&paths) == cached.markers {
            return Some(cached.names.clone());
        }
    }
    let (names, markers) = detect()?;
    *memo = Some(FrameworkMemo { files_key, names: names.clone(), markers });
    Some(names)
}
