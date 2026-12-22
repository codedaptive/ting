use std::collections::HashSet;
use std::path::Path;

use ::shared::FileSource;

pub(in crate::discover) fn listed_under_other_case(
    files: &dyn FileSource,
    root: &Path,
    rel: &str,
    listed: &HashSet<String>,
) -> bool {
    listed
        .iter()
        .filter(|path| path.eq_ignore_ascii_case(rel))
        .any(|path| same_file(files, &root.join(path), &root.join(rel)))
}

fn same_file(files: &dyn FileSource, a: &Path, b: &Path) -> bool {
    let (Ok(left), Ok(right)) = (files.metadata(a), files.metadata(b)) else {
        return false;
    };
    match (left.identity, right.identity) {
        (Some(left), Some(right)) => left == right,
        _ => matches!((files.canonicalize(a), files.canonicalize(b)), (Ok(a), Ok(b)) if a == b),
    }
}
