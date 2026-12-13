//! `receiver_name`: the receiver a `….name(` is written on, arguments dropped.

use std::sync::OnceLock;

use regex::Regex;

/// The receiver the text before a `.name(` is written on, as its path and dotted identifiers with arguments dropped
/// (fork `rustGoReceiverName`): `Command::new("x").short_flag('f').` gives `Command::new.short_flag`, `arg!(…).` gives
/// `arg`, a parenthesized composite literal `(JSON{data}).` gives `JSON`. Read backwards to the expression's start;
/// an unbalanced bracket gives the empty string.
pub(crate) fn receiver_name(text: &str) -> String {
    static LITERAL: OnceLock<Regex> = OnceLock::new();
    let literal = LITERAL.get_or_init(|| {
        Regex::new(r"^\(\s*&?\s*([A-Za-z_][\w.]*)\s*\{")
            .expect("the literal pattern is a valid regex")
    });
    let src = match text.trim_end().strip_suffix('.') {
        Some(head) => head.trim_end(),
        None => text,
    };
    let src: Vec<char> = src.chars().collect();
    let mut out: Vec<char> = Vec::new();
    let mut i = src.len() as isize - 1;
    while i >= 0 {
        let ch = src[i as usize];
        if matches!(ch, ')' | ']' | '}') {
            let open = match ch {
                ')' => '(',
                ']' => '[',
                _ => '{',
            };
            let mut depth = 0;
            let mut j = i;
            while j >= 0 {
                let c = src[j as usize];
                if c == ch {
                    depth += 1;
                } else if c == open {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j -= 1;
            }
            if j < 0 {
                return String::new();
            }
            if ch == ')' && out.is_empty() {
                let group: String = src[j as usize..=i as usize].iter().collect();
                if let Some(c) = literal.captures(&group) {
                    return c[1].to_string();
                }
            }
            i = j - 1;
        } else if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '$' | '.' | ':' | '!') {
            if ch != '!' {
                out.insert(0, ch);
            }
            i -= 1;
        } else {
            break;
        }
    }
    let name: String = out.into_iter().collect();
    name.trim_matches(|c| c == '.' || c == ':').to_string()
}
