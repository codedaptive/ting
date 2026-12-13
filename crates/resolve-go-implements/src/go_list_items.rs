//! `go_list_items`: the top-level items of a Go bracketed list (fork 4fdda779, callback-synthesizer.ts:914-956,
//! `goListItems`).

/// The top-level items of the Go bracketed list opening at byte `open` of `text`, each trimmed, and the byte offset
/// where the list closes: the parameters of `(ctx context.Context, a, b int)` are `ctx context.Context`, `a` and
/// `b int`. `()`, `[]` and `{}` share one depth count, so only a comma at depth 1 splits; string and rune literals
/// are kept whole without looking inside, and a comment reads as one space. `None` when the list, a literal or a
/// comment never closes.
///
/// The fork walks UTF-16 units; this walks bytes. Every byte it decides on is ASCII, and UTF-8 never uses an ASCII
/// byte inside a longer character, so the items and offsets are the fork's for the same characters.
pub(crate) fn go_list_items(text: &str, open: usize) -> Option<(Vec<String>, usize)> {
    let b = text.as_bytes();
    let mut items = Vec::new();
    let mut depth = 0isize;
    let mut item: Vec<u8> = Vec::new();
    let mut i = open;
    while i < b.len() {
        let c = b[i];
        match c {
            b'/' if matches!(b.get(i + 1), Some(b'/' | b'*')) => {
                // Resume after the newline that ends a line comment, or after the `/` of a block comment's `*/`.
                i = if b[i + 1] == b'/' { find(b, b"\n", i)? } else { find(b, b"*/", i + 2)? + 1 };
                item.push(b' ');
            }
            b'"' | b'`' | b'\'' => {
                let mut j = i + 1;
                while j < b.len() && b[j] != c {
                    j += if c != b'`' && b[j] == b'\\' { 2 } else { 1 };
                }
                if j >= b.len() {
                    return None;
                }
                item.extend_from_slice(&b[i..=j]);
                i = j;
            }
            b'(' | b'[' | b'{' => {
                depth += 1;
                if depth != 1 {
                    item.push(c);
                }
            }
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    push_item(&mut items, &item);
                    return Some((items, i));
                }
                item.push(c);
            }
            b',' if depth == 1 => {
                push_item(&mut items, &item);
                item.clear();
            }
            _ => item.push(c),
        }
        i += 1;
    }
    None
}

/// The first offset at or after `from` where `needle` starts.
fn find(b: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    b.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

/// Adds the item, trimmed, unless it is blank.
fn push_item(items: &mut Vec<String>, item: &[u8]) {
    let text = String::from_utf8_lossy(item);
    let trimmed = text.trim();
    if !trimmed.is_empty() {
        items.push(trimmed.to_string());
    }
}
