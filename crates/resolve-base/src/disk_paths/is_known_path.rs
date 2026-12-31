use std::collections::HashSet;

pub(crate) fn is_known_path(known: &HashSet<String>, path: &str) -> bool {
    known.contains(path) || (path.contains('\\') && known.contains(&path.replace('\\', "/")))
}
