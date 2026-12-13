//! `declared_type_text`: the text of the type a Pascal data declaration declares.

use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_model::{Node, NodeKind};

use resolve_pascal_outline::blank_pascal_comments;
use resolve_pascal_routines::find_word;

/// How many lines from its first a comma list is followed for its type (pascal-scope.ts:1100).
const LIST_LINES: usize = 6;

/// The text after the `:` that gives a field's, variable's, constant's or property's type, from there to the end of
/// the line, trimmed (`TFoo;` for `FFoo: TFoo; // the foo`, comments blanked); `""` when none is written, as for a
/// published `property OnClick;` (the fork's `declaredTypeText`, pascal-scope.ts:1086-1108). A name in a comma list
/// (`FOnLoad,` above `FOnSave: TSaveEvent;`) takes the type the list ends with, read on while a line ends in a comma,
/// six lines at most. The fork's per-name pattern is matched by scanning, so no pattern is compiled per node.
pub fn declared_type_text(node: &Node, ctx: &dyn ResolutionContext) -> String {
    let lines = file_lines(ctx, &node.file_path).unwrap_or_default();
    let name = node.name.to_ascii_lowercase();
    let property = node.kind == NodeKind::Property;
    let start = usize::try_from(node.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
    let mut text = String::new();
    for line in lines.iter().skip(start).take(LIST_LINES) {
        text.push(' ');
        text.push_str(&blank_pascal_comments(line));
        if let Some(found) = type_after(&text, &name, property) {
            return found.trim().to_string();
        }
        if property || !text.trim_end().ends_with(',') {
            break;
        }
    }
    String::new()
}

/// The text after the type's `:` at the first place `name` is declared in `text`: `property Name [index] :` for a
/// property, else `Name`, a comma list after it, an optional comma, then a `:` that is not `:=`.
fn type_after<'t>(text: &'t str, name: &str, property: bool) -> Option<&'t str> {
    let mut from = 0;
    while let Some(at) = find_word(text, name, from) {
        let after = at + name.len();
        let found = if property { property_type(text, at, after) } else { listed_type(&text[after..]) };
        if found.is_some() {
            return found;
        }
        from = at + 1;
    }
    None
}

/// `\bproperty\s+` before `at`, then after `after` an optional `[...]` and the `:`.
fn property_type(text: &str, at: usize, after: usize) -> Option<&str> {
    let before = text[..at].trim_end();
    let keyword = before.len().checked_sub("property".len())?;
    let spaced = before.len() < at;
    let bounded = keyword == 0 || !is_word_byte(before.as_bytes()[keyword - 1]);
    if !spaced || !bounded || !before[keyword..].eq_ignore_ascii_case("property") {
        return None;
    }
    let mut rest = text[after..].trim_start();
    if let Some(index) = rest.strip_prefix('[') {
        rest = index[index.find(']')? + 1..].trim_start();
    }
    rest.strip_prefix(':')
}

/// `(\s*,\s*Ident)*\s*,?\s*:` not followed by `=`, at the start of `rest`.
fn listed_type(mut rest: &str) -> Option<&str> {
    loop {
        let Some(after_comma) = rest.trim_start().strip_prefix(',') else {
            break;
        };
        let next = after_comma.trim_start();
        let ident = identifier_len(next);
        rest = &next[ident..];
        if ident == 0 {
            break;
        }
    }
    let typed = rest.trim_start().strip_prefix(':')?;
    (!typed.starts_with('=')).then_some(typed)
}

/// The length of the ASCII identifier `rest` starts with, 0 for none.
fn identifier_len(rest: &str) -> usize {
    if !rest.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
        return 0;
    }
    rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len())
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
