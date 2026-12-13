//! The base classes of a Python class.

use std::sync::OnceLock;

use ::regex::Regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::python_ref_class::python_ref_class;

/// The base classes of the Python class `cls` that `python_ref_class` finds from its file (declared there, or given by
/// one of its imports), in the order written (fork `pythonBases`, name-matcher.ts:486-494). Generic arguments go
/// first, innermost brackets out, so `Base[str]` and `Pair[str, Dict[str, int]]` name `Base` and `Pair`; then each
/// comma-separated entry is looked up by `python_ref_class`, and entries that name no class it finds
/// (`metaclass=Meta`, a base the file cannot see) are left out.
pub fn python_bases(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<Node> {
    static BRACKETS: OnceLock<Option<Regex>> = OnceLock::new();
    let Some(brackets) = BRACKETS.get_or_init(|| Regex::new(r"\[[^\[\]]*\]").ok()).as_ref() else {
        return Vec::new();
    };
    let Some(mut bases) = python_base_list(cls, ctx) else {
        return Vec::new();
    };
    while brackets.is_match(&bases) {
        bases = brackets.replace_all(&bases, "").into_owned();
    }
    bases
        .split(',')
        .filter_map(|name| python_ref_class(name.trim(), &cls.file_path, ctx))
        .collect()
}

/// The base list of `cls` as written, between the parentheses after `class Name`, which may run over several lines:
/// black and ruff wrap a long list one base per line, so wrapped lines are joined with a space and a `#` comment is
/// dropped from each (fork `pythonBaseList`, name-matcher.ts:449-474). A PEP 695 parameter list before the `(`,
/// `class Repo[T: (int, str)](Base[T]):`, is skipped whole so its constraint tuple is not read as the bases. `None`
/// when anything else comes before a `(` (such as the `:` of a class without bases) or the list never closes.
fn python_base_list(cls: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    // The fork's `\w` is ASCII; the class name is matched the same way.
    static HEAD: OnceLock<Option<Regex>> = OnceLock::new();
    let head = HEAD.get_or_init(|| Regex::new(r"^\s*class\s+[A-Za-z0-9_]+").ok()).as_ref()?;
    let lines = file_lines(ctx, &cls.file_path).unwrap_or_default();
    let first = cls.start_line.checked_sub(1)? as usize;
    let head_end = head.find(lines.get(first)?)?.end();
    let mut list = String::new();
    let mut depth = 0usize;
    let mut params = 0i32;
    for i in first..cls.end_line.max(cls.start_line) as usize {
        let line = lines.get(i).map_or("", String::as_str);
        let text = if i == first { &line[head_end..] } else { line };
        let text = text.split('#').next().unwrap_or_default();
        for ch in text.chars() {
            if depth == 0 {
                match ch {
                    '[' => params += 1,
                    ']' => params -= 1,
                    '(' if params == 0 => depth = 1,
                    _ if params == 0 && !ch.is_whitespace() => return None,
                    _ => {}
                }
                continue;
            }
            match ch {
                '(' => depth += 1,
                ')' if depth == 1 => return Some(list),
                ')' => depth -= 1,
                _ => {}
            }
            list.push(ch);
        }
        if depth > 0 {
            list.push(' ');
        }
    }
    None
}
