//! `rust_attributes_before`: the outer attributes written right before an offset.

/// The half-open byte spans of the outer attributes (`#[…]`) written right before `at` in blanked `code`, nearest
/// first (fork 4fdda779 name-matcher.ts:10272-10297). An inner attribute (`#![…]`) or any other text ends the scan.
pub fn rust_attributes_before(code: &str, at: usize) -> Vec<(usize, usize)> {
    let b = code.as_bytes();
    let last_text_before = |p: usize| (0..p).rev().find(|&i| !b[i].is_ascii_whitespace());
    let mut spans = Vec::new();
    let mut p = at.min(b.len());
    while let Some(close) = last_text_before(p).filter(|&q| b[q] == b']') {
        let mut depth = 0usize;
        let mut open = None;
        for i in (0..=close).rev() {
            match b[i] {
                b']' => depth += 1,
                b'[' => {
                    depth -= 1;
                    if depth == 0 {
                        open = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(hash) = open.and_then(last_text_before).filter(|&h| b[h] == b'#') else {
            break;
        };
        spans.push((hash, close + 1));
        p = hash;
    }
    spans
}
