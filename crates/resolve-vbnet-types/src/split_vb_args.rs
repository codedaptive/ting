//! `split_vb_args`: the top-level items of a parenthesized list.

use crate::vb_close_paren::vb_close_paren;

/// The trimmed top-level items of the parenthesized list opening at byte `open`, split at commas outside `()` and
/// `{}`; `None` when it does not close (fork `splitArgs`, vbnet-receivers.ts:124-141).
pub fn split_vb_args(text: &str, open: usize) -> Option<Vec<String>> {
    let close = vb_close_paren(text, open)?;
    let mut args = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in text.get(open + 1..close)?.chars() {
        match ch {
            '(' | '{' => depth += 1,
            ')' | '}' => depth -= 1,
            _ => {}
        }
        if ch == ',' && depth == 0 {
            args.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    args.push(cur);
    Some(args.iter().map(|a| a.trim().to_string()).collect())
}
