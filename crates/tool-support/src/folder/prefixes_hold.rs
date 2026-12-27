use std::path::Path;

pub(crate) fn prefixes_hold(prefixes: &[String], path: &str) -> bool {
    prefixes.iter().any(|prefix| Path::new(path).starts_with(prefix))
}
