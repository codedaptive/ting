//! `strip_c_style_comments`: the fork's `stripCommentsForRegex` for the C-style languages (`stripCStyle` in
//! `src/resolution/strip-comments.ts`).

/// `units` with its `//` and `/* */` comments turned to spaces, newlines kept, so a regex over the text sees no
/// commented-out code at the same offsets. String literals are skipped whole, so a `//` inside one stays: `"…"` and
/// `` `…` `` always, `'…'` when `single_quote_strings` (JavaScript and TypeScript). A `\` skips the unit after it; an
/// ordinary string ends at a newline, a template literal may cross lines.
pub(crate) fn strip_c_style_comments(units: &[u16], single_quote_strings: bool) -> Vec<u16> {
    const NL: u16 = b'\n' as u16;
    let at = |i: usize| units.get(i).copied().unwrap_or(0);
    let mut out = units.to_vec();
    let n = units.len();
    let mut i = 0;
    while i < n {
        let c = units[i];
        let c2 = at(i + 1);
        if c == u16::from(b'/') && c2 == u16::from(b'*') {
            let start = i;
            i += 2;
            while i < n && !(units[i] == u16::from(b'*') && at(i + 1) == u16::from(b'/')) {
                i += 1;
            }
            if i < n {
                i += 2;
            }
            blank(&mut out, start, i.min(n));
            continue;
        }
        if c == u16::from(b'/') && c2 == u16::from(b'/') {
            let start = i;
            while i < n && units[i] != NL {
                i += 1;
            }
            blank(&mut out, start, i);
            continue;
        }
        let quote = c == u16::from(b'"') || c == u16::from(b'`') || (single_quote_strings && c == u16::from(b'\''));
        if quote {
            i += 1;
            while i < n && units[i] != c {
                if units[i] == u16::from(b'\\') && i + 1 < n {
                    i += 2;
                    continue;
                }
                if c != u16::from(b'`') && units[i] == NL {
                    break;
                }
                i += 1;
            }
            if i < n && units[i] == c {
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    out
}

/// The fork's `blankRange`: spaces over `[start, end)`, newlines kept.
fn blank(out: &mut [u16], start: usize, end: usize) {
    for unit in &mut out[start..end] {
        if *unit != u16::from(b'\n') {
            *unit = u16::from(b' ');
        }
    }
}
