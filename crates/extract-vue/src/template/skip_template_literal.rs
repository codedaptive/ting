//! `skip_template_literal`: the fork's `skipTemplateLiteral` and `matchingBrace` (`src/extraction/vue-template-calls.ts`).

use super::skip_string;

/// The offset just past the template literal whose backtick is at `i` in `s` (a `js_view`), `end` when it does not
/// close before `end`. Each `${…}` substitution is reported to `on_substitution` as its `[start, end)` range, which
/// runs to the `}` matching its `{` (strings and nested template literals stepped over).
pub(crate) fn skip_template_literal(
    s: &[u8],
    i: usize,
    end: usize,
    on_substitution: &mut dyn FnMut(usize, usize),
) -> usize {
    let mut k = i + 1;
    while k < end {
        match s[k] {
            b'\\' => k += 2,
            b'`' => return k + 1,
            b'$' if s.get(k + 1) == Some(&b'{') => {
                let close = matching_brace(s, k + 2, end);
                on_substitution(k + 2, close);
                k = close + 1;
            }
            _ => k += 1,
        }
    }
    end
}

/// The fork's `matchingBrace`: the `}` closing a brace opened just before `i`, or `end`.
fn matching_brace(s: &[u8], i: usize, end: usize) -> usize {
    let mut depth = 0usize;
    let mut k = i;
    while k < end {
        match s[k] {
            b'"' | b'\'' => k = skip_string(s, k, end),
            b'`' => k = skip_template_literal(s, k, end, &mut |_, _| {}),
            b'{' => {
                depth += 1;
                k += 1;
            }
            b'}' if depth == 0 => return k,
            b'}' => {
                depth -= 1;
                k += 1;
            }
            _ => k += 1,
        }
    }
    end
}
