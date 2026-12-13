//! `rust_trailing_call`: the last call's callee and argument text.

pub(crate) fn rust_trailing_call(value: &str) -> Option<(&str, &str)> {
    if !value.ends_with(')') {
        return None;
    }
    let mut depth = 0;
    for (i, c) in value.bytes().enumerate().rev() {
        match c {
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' => {
                depth -= 1;
                if depth == 0 {
                    return (c == b'(')
                        .then(|| (value[..i].trim(), &value[i + 1..value.len() - 1]));
                }
            }
            _ => {}
        }
    }
    None
}
