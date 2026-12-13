//! `swift_head_of`: the supertypes a Swift declaration's head names.

use std::sync::OnceLock;

use regex::Regex;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The head of `decl` (up to 20 lines from its first) with comments dropped, then everything inside `<…>` and `(…)`
/// dropped, up to the body's `{`.
fn flat_head(decl: &Node, ctx: &dyn ResolutionContext) -> String {
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    static LINE: OnceLock<Regex> = OnceLock::new();
    let block = BLOCK.get_or_init(|| {
        Regex::new(r"(?s)/\*.*?\*/").expect("the block comment pattern is a valid regex")
    });
    let line = LINE.get_or_init(|| {
        Regex::new(r"//[^\n]*").expect("the line comment pattern is a valid regex")
    });
    let text = ctx.read_file(&decl.file_path).unwrap_or_default();
    let first = (decl.start_line as usize).saturating_sub(1);
    let last = (decl.end_line as usize).min(decl.start_line as usize + 20);
    let lines: Vec<&str> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .skip(first)
        .take(last.saturating_sub(first))
        .collect();
    let text = line
        .replace_all(&block.replace_all(&lines.join("\n"), " "), " ")
        .into_owned();
    let mut depth = 0usize;
    let mut flat = String::new();
    for ch in text.chars() {
        match ch {
            '<' | '(' => depth += 1,
            '>' | ')' => depth = depth.saturating_sub(1),
            '{' if depth == 0 => break,
            _ if depth == 0 => flat.push(ch),
            _ => {}
        }
    }
    flat
}

/// A Swift declaration's head (fork `swiftHeadOf`): the last identifier of each entry of its inheritance clause, read up
/// to the body with comments, attribute arguments and generic parameters dropped
/// (`@objc(ChartViewBase) open class ChartViewBase<T>: NSUIView, ChartDataProvider where T: Equatable {` gives
/// `NSUIView`, `ChartDataProvider`), and whether it is an `extension`.
pub(crate) fn swift_head_of(decl: &Node, ctx: &dyn ResolutionContext) -> (Vec<String>, bool) {
    static HEAD: OnceLock<Regex> = OnceLock::new();
    static CLAUSE: OnceLock<Regex> = OnceLock::new();
    static LAST: OnceLock<Regex> = OnceLock::new();
    let head = HEAD.get_or_init(|| {
        Regex::new(r"(?s)(?-u:\b)(class|struct|enum|protocol|extension|actor)\s+[\w.]+\s*(.*)$")
            .expect("the head pattern is a valid regex")
    });
    let clause = CLAUSE.get_or_init(|| {
        Regex::new(r"(?s)^:(.*?)(?:(?-u:\b)where(?-u:\b)|$)")
            .expect("the clause pattern is a valid regex")
    });
    let last = LAST.get_or_init(|| {
        Regex::new(r"([A-Za-z_]\w*)\s*$").expect("the name pattern is a valid regex")
    });
    let flat = flat_head(decl, ctx);
    let Some(found) = head.captures(&flat) else {
        return (Vec::new(), false);
    };
    let extension = &found[1] == "extension";
    let rest = found[2].trim().to_string();
    let entries = clause
        .captures(&rest)
        .map(|c| c[1].to_string())
        .unwrap_or_default();
    let supers = entries
        .split(',')
        .filter_map(|item| last.captures(item.trim()).map(|c| c[1].to_string()))
        .collect();
    (supers, extension)
}
