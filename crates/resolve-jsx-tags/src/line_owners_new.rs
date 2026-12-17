//! `LineOwners::new`: the owners of a file's lines (#2587; 4fdda779 callback-synthesizer.ts:2650-2695).

use std::sync::LazyLock;

use ::shared_model::{Node, NodeKind};
use regex::Regex;

use resolve_jsx_candidates::is_jsx_family;
use crate::line_owners::LineOwners;

type Pattern = LazyLock<Result<Regex, regex::Error>>;

/// What may precede a value's name on its first line: `export const`, `declare let`, …
static VALUE_HEAD: Pattern =
    LazyLock::new(|| Regex::new(r"^\s*(?:(?:export|declare|default|const|let|var)\s+)*$"));
/// What may follow a value on its last line.
static VALUE_TAIL: Pattern = LazyLock::new(|| Regex::new(r"^[\s;]*$"));

impl LineOwners {
    /// The owners of `in_file`'s lines; `lines` are the file's lines, read as code where `jsx_code` can. No owner
    /// without a JSX-family file node, and no file owner when every line of the file is held.
    pub(crate) fn new(in_file: &[Node], lines: &[&str]) -> Self {
        let file = in_file
            .iter()
            .find(|n| n.kind == NodeKind::File && is_jsx_family(n.language));
        let Some(file) = file else {
            return LineOwners { values: Vec::new(), file: None, held: Vec::new(), values_on: Vec::new() };
        };
        let mut held = vec![0u8; index(file.end_line) + 2];
        for n in in_file {
            let skipped = matches!(n.kind, NodeKind::File | NodeKind::Import | NodeKind::Export | NodeKind::Route);
            if skipped || n.start_line == 0 || n.end_line == 0 {
                continue;
            }
            let holds = matches!(n.kind, NodeKind::Method | NodeKind::Function | NodeKind::Component | NodeKind::Class);
            for slot in span(&mut held, n) {
                if *slot != 1 {
                    *slot = if holds { 1 } else { 2 };
                }
            }
        }
        // A top-level value: its first line is in no function or class.
        let values: Vec<Node> = in_file
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Constant | NodeKind::Variable) && is_jsx_family(n.language))
            .filter(|n| held.get(index(n.start_line)) != Some(&1))
            .cloned()
            .collect();
        let mut values_on = vec![0u8; held.len()];
        for v in &values {
            count_value(&mut values_on, v, lines);
        }
        let file_owns = held.iter().take(index(file.end_line) + 1).skip(1).any(|&h| h == 0);
        LineOwners { values, file: file_owns.then(|| file.clone()), held, values_on }
    }
}

/// Counts `v` on each line of its span. A line it shares with another statement (`const root = createRoot(el);
/// root.render(<App />)`) is no one's — not the value's, and not the file's — so its tags get no edge rather than
/// a wrong one. `lines` are read as code, so a comment there is no statement. Columns are read as chars.
fn count_value(values_on: &mut [u8], v: &Node, lines: &[&str]) {
    for slot in span(values_on, v) {
        *slot = (*slot + 1).min(2);
    }
    let line = |n: u32| n.checked_sub(1).and_then(|i| lines.get(index(i))).copied().unwrap_or("");
    let before: String = line(v.start_line).chars().take(index(v.start_column)).collect();
    let after: String = line(v.end_line).chars().skip(index(v.end_column)).collect();
    let fits = |re: &Pattern, text: &str| re.as_ref().is_ok_and(|re| re.is_match(text));
    if !fits(&VALUE_HEAD, &before) {
        if let Some(slot) = values_on.get_mut(index(v.start_line)) {
            *slot = 2;
        }
    }
    if !fits(&VALUE_TAIL, &after) {
        if let Some(slot) = values_on.get_mut(index(v.end_line)) {
            *slot = 2;
        }
    }
}

/// The slots of `n`'s lines, those within `slots`.
fn span<'s>(slots: &'s mut [u8], n: &Node) -> impl Iterator<Item = &'s mut u8> {
    slots
        .iter_mut()
        .take(index(n.end_line).saturating_add(1))
        .skip(index(n.start_line))
}

/// A line number as an index.
fn index(line: u32) -> usize {
    usize::try_from(line).unwrap_or(usize::MAX)
}
