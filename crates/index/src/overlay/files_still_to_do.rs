use std::collections::HashMap;

pub(super) fn files_still_to_do(
    candidates: &[String],
    written: &HashMap<String, String>,
    disk_hash: &dyn Fn(&str) -> Option<String>,
    finished: bool,
) -> Vec<String> {
    if finished {
        return Vec::new();
    }
    candidates
        .iter()
        .filter(|path| written.get(*path).is_none_or(|hash| disk_hash(path).as_ref() != Some(hash)))
        .cloned()
        .collect()
}
