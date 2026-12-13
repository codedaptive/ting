//! `cpp_base_clause`: the base clause a C or C++ class declaration writes.

use shared_model::Node;

/// How far past a class's first line its base clause may run (fork `HEAD_LINES`, cpp-type-aliases.ts:40).
const HEAD_LINES: usize = 12;

/// `line` from its UTF-16 code unit `column` on, as JavaScript's `slice` cuts it: the kernel counts columns in UTF-16
/// units. Empty when the column is past the line's end.
fn from_column(line: &str, column: u32) -> &str {
    let mut units = 0;
    for (at, c) in line.char_indices() {
        if units >= column as usize {
            return &line[at..];
        }
        units += c.len_utf16();
    }
    ""
}

/// The index of the first `:` in `text` that is not half of a `::` (the fork's `/(?<!:):(?!:)/`).
fn lone_colon(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    (0..bytes.len()).find(|&i| {
        bytes[i] == b':' && (i == 0 || bytes[i - 1] != b':') && bytes.get(i + 1) != Some(&b':')
    })
}

/// What `decl`'s declaration in `lines` (its file's) writes between the `:` that opens its base clause and the `{` of
/// its body: ` public Base ` for `struct Child : public Base {`, read from its first line's column over at most
/// `HEAD_LINES` lines (fork `baseClassesOf`, cpp-type-aliases.ts:528-539). None for a forward declaration (a `;`
/// before any `{`), a declaration with no `{` in reach or no base clause.
pub fn cpp_base_clause(decl: &Node, lines: &[String]) -> Option<String> {
    let start = (decl.start_line as usize).checked_sub(1)?;
    let head = lines.get(start..)?;
    let (first, rest) = head[..head.len().min(HEAD_LINES)].split_first()?;
    let mut text = from_column(first, decl.start_column).to_owned();
    for line in rest {
        text.push('\n');
        text.push_str(line);
    }
    let before = &text[..text.find('{')?];
    if before.contains(';') {
        return None;
    }
    Some(before[lone_colon(before)? + 1..].to_owned())
}
