//! `split_parameters`: a parameter list's items.

use resolve_dart_lexer::trim_space;

/// A parameter list's items, split at its top-level commas, the optional group's items (`{…}` / `[…]`, always last)
/// included in place of the group; blank items dropped (fork `splitParameters`, `dart-local-scope.ts:276-299`).
pub fn split_parameters(list: &[u8]) -> Vec<&[u8]> {
    let mut items = Vec::new();
    let mut depth = 0_i32;
    let mut start = 0;
    for (i, &ch) in list.iter().enumerate() {
        if depth == 0 && (ch == b'{' || ch == b'[') && trim_space(&list[start..i]).is_empty() {
            let closer = if ch == b'{' { b'}' } else { b']' };
            let close = list.iter().rposition(|&c| c == closer).filter(|&c| c > i).unwrap_or(list.len());
            items.extend(split_parameters(&list[i + 1..close]));
            return items;
        }
        match ch {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
        if ch == b',' && depth == 0 {
            if !trim_space(&list[start..i]).is_empty() {
                items.push(&list[start..i]);
            }
            start = i + 1;
        }
    }
    if !trim_space(&list[start..]).is_empty() {
        items.push(&list[start..]);
    }
    items
}
