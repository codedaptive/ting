//! `is_python_from_import_module`: whether a Python `imports` reference is the module of a `from X import`
//! (name-matcher.ts:26030-26048).

use resolve_base_model::context::ResolutionContext;
use resolve_base_python_text::is_python_word_char;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;

/// How many lines a `\` continuation may pull in after the reference's own line.
const MAX_CONTINUED_LINES: u32 = 3;

/// Whether `r` is the module of a Python `from X import ...`, which the extractor references at the statement's start:
/// its line (1-based), at its column (UTF-16 code units), reads `from`, whitespace, the reference name, then whitespace
/// and the word `import`. A trailing `\` continues the statement onto the next line, up to three more. The module
/// names a module or package, never a symbol: `from app import email` is not a use of a variable named `app`.
pub fn is_python_from_import_module(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if r.language != Language::Python || r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
        return false;
    }
    let Some(content) = ctx.read_file(&r.file_path) else {
        return false;
    };
    let lines: Vec<&str> = content.lines().collect();
    let Some(line) = (r.line as usize).checked_sub(1).and_then(|i| lines.get(i)) else {
        return false;
    };
    let start = byte_column(line, r.column);
    if !line[start..].starts_with("from") {
        return false;
    }
    let mut text = line[start + 4..].to_string();
    let mut next = r.line;
    while next < r.line + MAX_CONTINUED_LINES {
        let Some(open) = text.trim_end().strip_suffix('\\') else {
            break;
        };
        text = format!("{open} {}", lines.get(next as usize).copied().unwrap_or(""));
        next += 1;
    }
    let name = text.trim_start();
    if name.len() == text.len() {
        return false;
    }
    let Some(after) = name.strip_prefix(r.reference_name.as_str()) else {
        return false;
    };
    let keyword = after.trim_start();
    keyword.len() < after.len()
        && keyword
            .strip_prefix("import")
            .is_some_and(|tail| !tail.starts_with(is_python_word_char))
}

/// The byte offset in `line` of `column` UTF-16 code units, clamped to the line's end.
fn byte_column(line: &str, column: u32) -> usize {
    let mut units = 0;
    for (byte, ch) in line.char_indices() {
        if units >= column as usize {
            return byte;
        }
        units += ch.len_utf16();
    }
    line.len()
}
