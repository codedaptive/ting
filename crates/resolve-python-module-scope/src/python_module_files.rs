//! The repo files a Python module path can name.

use resolve_base_model::context::ResolutionContext;
use shared_model::NodeKind;

/// The indexed files the Python module path `dotted` can name from `from_file` (fork `pythonModuleFiles`,
/// name-matcher.ts:1173-1188): `<rel>.py`, `<rel>.pyi` or `<rel>/__init__.py`, where `<rel>` is the path's names
/// joined by `/`. A relative path (`..settings`) is anchored at `from_file`'s directory, one level up per dot after
/// the first, and must match exactly; an absolute one also matches as a path suffix, so a source root (`src/`)
/// still resolves and two files sharing the tail (`x/settings.py`, `y/settings.py`) both come back. Empty when the
/// path names no module (`..`).
pub(crate) fn python_module_files(
    dotted: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
) -> Vec<String> {
    let dots = dotted.len() - dotted.trim_start_matches('.').len();
    let parts: Vec<&str> = dotted[dots..].split('.').filter(|p| !p.is_empty()).collect();
    let Some(last) = parts.last() else {
        return Vec::new();
    };
    let mut dir = String::new();
    if dots > 0 {
        dir = dirname(&from_file.replace('\\', "/"));
        for _ in 1..dots {
            dir = dirname(&dir);
        }
        if dir == "." {
            dir.clear();
        }
    }
    let rel = std::iter::once(dir.as_str())
        .chain(parts.iter().copied())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    let wanted = [format!("{rel}.py"), format!("{rel}.pyi"), format!("{rel}/__init__.py")];
    let matches = |file: &str| {
        wanted.iter().any(|want| file == want || (dots == 0 && file.ends_with(&format!("/{want}"))))
    };
    [format!("{last}.py"), format!("{last}.pyi"), "__init__.py".to_string()]
        .iter()
        .flat_map(|file_name| ctx.get_nodes_by_name(file_name))
        .filter(|n| n.kind == NodeKind::File && matches(&n.file_path))
        .map(|n| n.file_path)
        .collect()
}

/// Node's `path.posix.dirname`: the path before the last `/` that follows a name (trailing slashes ignored), `.`
/// when there is none, `/` for a name at the root (`//` when the path starts with two).
fn dirname(path: &str) -> String {
    let bytes = path.as_bytes();
    let root = bytes.first() == Some(&b'/');
    let mut named = false;
    let end = (1..bytes.len()).rev().find(|&i| {
        if bytes[i] != b'/' {
            named = true;
            return false;
        }
        named
    });
    match end {
        None if root => "/".into(),
        None => ".".into(),
        Some(1) if root => "//".into(),
        Some(end) => path[..end].into(),
    }
}
