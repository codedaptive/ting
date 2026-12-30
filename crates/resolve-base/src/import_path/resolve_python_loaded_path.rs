use super::PythonModuleIndex;
use crate::paths::{dir_of, join_path};

pub(crate) fn resolve_python_loaded_path(
    location: &str,
    from_file: &str,
    index: &PythonModuleIndex,
) -> Option<String> {
    if let Some(name) = location.strip_prefix("./") {
        let sibling = join_path(dir_of(from_file), name);
        return index.files.contains(&sibling).then_some(sibling);
    }
    let mut matches = index.files.iter().filter(|file| {
        file.strip_suffix(location)
            .is_some_and(|prefix| prefix.is_empty() || prefix.ends_with('/'))
    });
    let only = matches.next()?;
    matches.next().is_none().then(|| only.clone())
}
