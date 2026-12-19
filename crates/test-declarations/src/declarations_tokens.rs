use crate::declarations_literals::skipped;
use crate::Syntax;

pub(crate) fn tokens(mut text: &str, syntax: Syntax) -> impl Iterator<Item = (&str, usize)> {
    let mut line = 1;
    std::iter::from_fn(move || {
        while let Some(ch) = text.chars().next() {
            let rest = if ch.is_whitespace() {
                &text[ch.len_utf8()..]
            } else if let Some(after) = skipped(text, syntax) {
                after
            } else {
                let (token, after) = text.split_at(token_len(text, syntax, ch));
                text = after;
                return Some((token, line));
            };
            line += text[..text.len() - rest.len()].matches('\n').count();
            text = rest;
        }
        None
    })
}

fn token_len(text: &str, syntax: Syntax, first: char) -> usize {
    if syntax == Syntax::Swift && first == '`' {
        if let Some(end) = text[1..].find('`') {
            return end + 2;
        }
    }
    let word = match syntax {
        Syntax::Rust if first == '\'' => &text[1..],
        Syntax::Rust => text.strip_prefix("r#").unwrap_or(text),
        Syntax::Swift => text,
    };
    let tail = word.trim_start_matches(|c: char| c == '_' || c.is_alphanumeric());
    first.len_utf8().max(text.len() - tail.len())
}
