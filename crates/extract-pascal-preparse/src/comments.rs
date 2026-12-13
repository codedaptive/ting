use super::units::{index_of, is_space, last_index_of, unit_at, LBRACE, LF, LPAREN, QUOTE, RBRACE, RPAREN, SLASH, STAR};

/// Whether a comment (`{`, `(*` or `//`) starts at `i`.
pub(crate) fn is_comment_start(s: &[u16], i: usize) -> bool {
    let c = unit_at(s, i);
    let next = unit_at(s, i + 1);
    c == LBRACE || (c == LPAREN && next == STAR) || (c == SLASH && next == SLASH)
}

/// The index after the comment or string that starts at `i`, or `None` when none does. Pascal comments are `{…}`
/// (compiler directives included), `(*…*)` and `//…` (which ends before its line feed); an unclosed comment runs to
/// the end of `s`. A string is `'…'` with `''` for a quote, and ends before its line feed when unterminated.
pub(crate) fn comment_or_string_end(s: &[u16], i: usize) -> Option<usize> {
    let c = unit_at(s, i);
    if c == LBRACE {
        return Some(index_of(s, &[RBRACE], i + 1).map_or(s.len(), |e| e + 1));
    }
    if c == LPAREN && unit_at(s, i + 1) == STAR {
        return Some(index_of(s, &[STAR, RPAREN], i + 2).map_or(s.len(), |e| e + 2));
    }
    if c == SLASH && unit_at(s, i + 1) == SLASH {
        return Some(index_of(s, &[LF], i + 2).unwrap_or(s.len()));
    }
    if c != QUOTE {
        return None;
    }
    let mut j = i + 1;
    while j < s.len() {
        let d = s[j];
        if d == QUOTE {
            if unit_at(s, j + 1) != QUOTE {
                return Some(j + 1);
            }
            j += 2;
            continue;
        }
        if d == LF {
            return Some(j);
        }
        j += 1;
    }
    Some(j)
}

/// The index of the first unit from `i` that is neither whitespace nor in a comment.
pub(crate) fn skip_trivia(s: &[u16], mut i: usize) -> usize {
    while i < s.len() {
        if is_space(s[i]) {
            i += 1;
        } else if is_comment_start(s, i) {
            i = comment_or_string_end(s, i).unwrap_or(s.len());
        } else {
            break;
        }
    }
    i
}

/// The index after the last unit before `i` that is neither whitespace nor in a `{…}` or `(*…*)` comment. A `}` or
/// `*)` with no opener before it is code. A `//` comment is not skipped: it reads backwards as code.
pub(crate) fn token_end_before(s: &[u16], mut i: usize) -> usize {
    loop {
        while i > 0 && is_space(s[i - 1]) {
            i -= 1;
        }
        let opener = if i > 0 && s[i - 1] == RBRACE {
            last_index_of(s, &[LBRACE], i.saturating_sub(2))
        } else if i > 1 && s[i - 1] == RPAREN && unit_at(s, i - 2) == STAR {
            last_index_of(s, &[LPAREN, STAR], i.saturating_sub(3))
        } else {
            return i;
        };
        match opener {
            Some(open) => i = open,
            None => return i,
        }
    }
}
