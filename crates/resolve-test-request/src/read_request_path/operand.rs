/// A `.` before a digit is a decimal point, not PHP's concatenation.
pub(super) fn is_decimal_point(b: &[u8], i: usize, concat: u8) -> bool {
    concat == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit)
}

/// Index of the `}` closing the `{` at `open`, or the last index of `b` (4fdda779 :1013-1021).
pub(super) fn close_brace(b: &[u8], open: usize) -> usize {
    let mut depth = 0;
    for (i, &c) in b.iter().enumerate().skip(open) {
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
            if depth == 0 {
                return i;
            }
        }
    }
    b.len() - 1
}

/// End of a concatenated operand starting at `i`: the next top-level concatenation, `,`, `;` or unmatched `)`/`]`
/// (4fdda779 :1023-1041).
pub(super) fn operand_end(b: &[u8], mut i: usize, concat: u8) -> usize {
    let mut depth = 0;
    while i < b.len() {
        let c = b[i];
        match c {
            b'"' | b'\'' => {
                i += 1;
                while i < b.len() && b[i] != c {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'(' | b'[' => depth += 1,
            b')' | b']' if depth == 0 => return i,
            b')' | b']' => depth -= 1,
            b',' | b';' if depth == 0 => return i,
            _ if depth == 0 && c == concat && !is_decimal_point(b, i, concat) => return i,
            // `$user->id`: an arrow is part of the operand, not a concatenation.
            b'-' if b.get(i + 1) == Some(&b'>') => i += 1,
            _ => {}
        }
        i += 1;
    }
    i
}
