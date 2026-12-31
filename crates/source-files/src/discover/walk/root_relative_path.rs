use std::path::Path;

use crate::file_access::canonical_path;
use ::shared::FileSource;
use crate::discover::normalize_path;

pub(in crate::discover) fn root_relative_path(files: &dyn FileSource, root: &Path, path: &Path) -> Option<String> {
    if path.is_relative() {
        return lexical(&path.to_string_lossy());
    }
    if let Ok(rest) = path.strip_prefix(root) {
        return lexical(&rest.to_string_lossy());
    }
    lexical(&below_root_alias(files, root, path)?.to_string_lossy())
}

fn below_root_alias<'a>(files: &dyn FileSource, root: &Path, path: &'a Path) -> Option<&'a Path> {
    let root = canonical_path(files, root)?;
    let ancestor = path.ancestors().find(|ancestor| canonical_path(files, ancestor).is_some_and(|real| real == root))?;
    path.strip_prefix(ancestor).ok()
}

fn lexical(path: &str) -> Option<String> {
    let path = normalize_path(path);
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}
