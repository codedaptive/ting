//! `file_lines`: a file's lines.

use std::sync::Arc;
use super::ResolutionContext;
use std::collections::HashMap;

/// The lines of the file at `path` (split at `\n` or `\r\n`), shared rather than copied, or `None` when it cannot be
/// read (`ResolutionContext::read_lines`).
pub fn file_lines(ctx: &dyn ResolutionContext, path: &str) -> Option<Arc<[String]>> {
    ctx.read_lines(path)
}

/// `text` split at `\n`, one trailing `\r` dropped from each line: the split every `read_lines` makes.
pub fn split_lines(text: &str) -> Arc<[String]> {
    text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect()
}

/// Each path keyed by its stem lowered with `to_lowercase` (Unicode, as a COPY member is matched), the paths of one
/// stem in input order. The returned paths are the input strings unchanged.
pub fn stem_index(files: &[String]) -> HashMap<String, Vec<String>> {
    let mut index: HashMap<String, Vec<String>> = HashMap::new();
    for path in files {
        let key = stem(&path.replace('\\', "/")).to_lowercase();
        index.entry(key).or_default().push(path.clone());
    }
    index
}

/// The basename up to its last `.`, or the whole basename when it has none or starts with its only one (`.cpy`).
fn stem(path: &str) -> &str {
    let base = path.rsplit('/').next().unwrap_or(path);
    match base.rfind('.') {
        Some(dot) if dot > 0 => &base[..dot],
        _ => base,
    }
}
