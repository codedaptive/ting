//! `pick`: one of several declarations of a C or C++ type, by where it is written.

use resolve_rank::shared_dir_depth;
use shared_model::Node;

/// `path` without its last extension (fork `stem`, `/\.[^./\\]+$/`).
fn stem(path: &str) -> &str {
    match path.rfind('.') {
        Some(dot) if dot + 1 < path.len() && !path[dot + 1..].contains(['/', '\\']) => &path[..dot],
        _ => path,
    }
}

/// One of `nodes` for code in `file` (fork `pick`, cpp-supertypes.ts:422-437): the one in `file` itself, then one in a
/// file of the same stem (its header), then the one sharing the most leading directories with `file`, the first on a
/// tie. None only for no nodes.
pub(crate) fn pick<'a>(nodes: &[&'a Node], file: &str) -> Option<&'a Node> {
    if nodes.len() <= 1 {
        return nodes.first().copied();
    }
    if let Some(own) = nodes.iter().find(|n| n.file_path == file) {
        return Some(own);
    }
    if let Some(header) = nodes.iter().find(|n| stem(&n.file_path) == stem(file)) {
        return Some(header);
    }
    nodes.iter().copied().fold(None, |best: Option<&Node>, n| match best {
        Some(b) if shared_dir_depth(&n.file_path, file) <= shared_dir_depth(&b.file_path, file) => Some(b),
        _ => Some(n),
    })
}
