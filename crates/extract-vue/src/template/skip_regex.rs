//! `skip_regex`: the fork's `skipRegex` (`src/extraction/vue-template-calls.ts`).

/// The offset just past the regex literal whose `/` is at `i` in `s` (a `js_view`), where an operand is expected:
/// to its closing `/` outside a `[…]` class, then its flags. A newline before it, or no closing `/` before `end`,
/// means it was not a regex: `i + 1`.
pub(crate) fn skip_regex(s: &[u8], i: usize, end: usize) -> usize {
    let mut k = i + 1;
    let mut in_class = false;
    while k < end {
        match s[k] {
            b'\\' => {
                k += 2;
                continue;
            }
            b'\n' => return i + 1,
            b'[' => in_class = true,
            b']' => in_class = false,
            b'/' if !in_class => {
                k += 1;
                while k < end && s[k].is_ascii_alphabetic() {
                    k += 1;
                }
                return k;
            }
            _ => {}
        }
        k += 1;
    }
    i + 1
}
