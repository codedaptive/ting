//! `angle_close`: the `>` closing a `<`.

/// The offset of the `>` closing the `<` at `at`, looking no further than `limit` (the fork's `angleClose`). `->` and
/// `=>` close nothing; a `;`, `{` or `}` first means the `<` was no bracket (a comparison), and the answer is `None`.
pub fn angle_close(code: &[u8], at: usize, limit: usize) -> Option<usize> {
    let mut depth = 0i32;
    for i in at..limit.min(code.len()) {
        let prev = if i > 0 { code[i - 1] } else { 0 };
        match code[i] {
            b'<' => depth += 1,
            b'>' if prev != b'-' && prev != b'=' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b';' | b'{' | b'}' => return None,
            _ => {}
        }
    }
    None
}
