//! `scala_receiver_name`: the receiver a Scala `….name` is written on.

/// JavaScript's `[\w$.]`.
fn is_receiver_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '.'
}

/// The receiver a Scala `….name` is written on, read backwards from the text before the name (fork
/// `scalaReceiverName`, `name-matcher.ts:7759-7780`): its dotted identifiers with call and type arguments dropped,
/// so `proc("bash").` gives `proc`, `Alternative[List].` gives `Alternative` and `checker.value.` gives
/// `checker.value`. An unbalanced bracket gives "".
pub(crate) fn scala_receiver_name(before: &str) -> String {
    let text = before.trim_end();
    let text = text.strip_suffix('.').unwrap_or(text).trim_end();
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<char> = Vec::new();
    // `i` is one past the character being read.
    let mut i = chars.len();
    while i > 0 {
        let ch = chars[i - 1];
        if ch == ')' || ch == ']' {
            let open = if ch == ')' { '(' } else { '[' };
            let mut depth = 0;
            loop {
                if i == 0 {
                    return String::new();
                }
                let c = chars[i - 1];
                if c == ch {
                    depth += 1;
                } else if c == open {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                i -= 1;
            }
            i -= 1;
        } else if is_receiver_char(ch) {
            out.push(ch);
            i -= 1;
        } else {
            break;
        }
    }
    out.iter().rev().collect::<String>().trim_matches('.').to_owned()
}
