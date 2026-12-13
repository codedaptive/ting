//! `go_assertion_bindings`: the names a Go file may bind from a type assertion.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_memo::GoMemo;

/// A name, perhaps a second, then `:=` or `=`, not after a word character or a `.`; the fork's `(?!=)` is checked
/// after each match (fork line 26608).
static BINDING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?:^|[^A-Za-z0-9_.])([A-Za-z_][A-Za-z0-9_]*)\s*(?:,\s*[A-Za-z_][A-Za-z0-9_]*\s*)?:?=").ok()
});

/// The longest line read, in UTF-16 units (fork line 26607): a longer one is generated data.
const MAX_LINE: usize = 10_000;

/// The names `file` may bind from a type assertion: the first name before each `:=` or `=` on a line that asserts a
/// type (holds `.(`), so that only calls through those names read the file's scopes (fork `goAssertionBindings`,
/// `src/resolution/name-matcher.ts:26595-26614`). Empty for a file that cannot be read. Kept per file in `go`.
pub fn go_assertion_bindings(file: &str, ctx: &dyn ResolutionContext, go: &GoMemo) -> Rc<HashSet<String>> {
    if let Some(hit) = go.assertion_bindings.borrow().get(file) {
        return Rc::clone(hit);
    }
    let mut names = HashSet::new();
    if let (Some(lines), Some(binding)) = (go.packages.lines(ctx, file), BINDING.as_ref()) {
        for line in lines.iter().filter(|l| l.contains(".(") && l.encode_utf16().count() <= MAX_LINE) {
            for found in binding.captures_iter(line) {
                if found.get(0).is_some_and(|m| !line[m.end()..].starts_with('=')) {
                    names.insert(found[1].to_string());
                }
            }
        }
    }
    let names = Rc::new(names);
    go.assertion_bindings.borrow_mut().insert(file.to_string(), Rc::clone(&names));
    names
}
