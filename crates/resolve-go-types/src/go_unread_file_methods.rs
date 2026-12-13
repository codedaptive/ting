//! `go_unread_file_methods`: the methods a Go file the index didn't read declares, from its text.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_memo::GoMemo;

/// How large an unread Go file may be for its method declarations to be read from its text (fork
/// `GO_UNREAD_SCAN_BYTES`, `src/resolution/name-matcher.ts:27075`).
const GO_UNREAD_SCAN_BYTES: usize = 32 * 1024 * 1024;

/// A method declaration at a line's start: `func (m *PersistentVolumeClaim) Unmarshal(`.
static METHOD_DECL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^func\s*\(\s*(?:[A-Za-z_][A-Za-z0-9_]*\s+)?\*?\s*([A-Za-z_][A-Za-z0-9_]*)\s*(?:\[[^\]\n]*\])?\s*\)\s*([A-Za-z_][A-Za-z0-9_]*)\s*[\[(]",
    )
    .ok()
});

/// Each `Type::Method` the Go file `file_path` declares, read from its text (fork `goUnreadFileMethods`,
/// `src/resolution/name-matcher.ts:27077-27100`). `None` when the file is larger than 32 MiB, or can't be read. Kept
/// per file in `go`.
pub(crate) fn go_unread_file_methods(
    file_path: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Rc<HashSet<String>>> {
    if let Some(hit) = go.unread_methods.borrow().get(file_path) {
        return hit.clone();
    }
    let methods = ctx
        .read_file(file_path)
        .filter(|text| text.len() <= GO_UNREAD_SCAN_BYTES)
        .zip(METHOD_DECL.as_ref())
        .map(|(text, decl)| Rc::new(decl.captures_iter(&text).map(|m| format!("{}::{}", &m[1], &m[2])).collect()));
    go.unread_methods.borrow_mut().insert(file_path.to_string(), methods.clone());
    methods
}
