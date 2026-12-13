//! `csharp_past_attributes`: where C# text goes on past its attribute lists.

use std::sync::LazyLock;

use regex::Regex;

// Fork `CSHARP_ATTRIBUTE_PIECE` (`name-matcher.ts:8164`): what decides where an attribute list ends, a bracket or a
// literal that may hold one. A compile error ends the scan at the first list.
static PIECE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r#"@"(?:[^"]|"")*"|"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|[\[\]]"#)
});

/// Fork `CSHARP_TRIVIA` (`name-matcher.ts:8162`), sticky at `at`: past space, `//` and `#` lines and closed `/* */`
/// comments, which may stand between attribute lists. Space includes U+FEFF, a byte-order mark, as JavaScript's `\s`
/// does.
fn past_trivia(text: &str, mut at: usize) -> usize {
    loop {
        let rest = &text[at..];
        if let Some(space) = rest.chars().next().filter(|&c| c.is_whitespace() || c == '\u{feff}') {
            at += space.len_utf8();
        } else if rest.starts_with("//") || rest.starts_with('#') {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if let Some(end) = rest.strip_prefix("/*").and_then(|body| body.find("*/")) {
            at += end + 4;
        } else {
            return at;
        }
    }
}

/// Fork `csharpPastAttributes` (`name-matcher.ts:8167-8185`): the byte offset where `text` goes on past the attribute
/// lists (`[…]`, brackets inside literals not counting) that open at `from`, trivia between them skipped. A list that
/// never closes ends the scan where it opens.
pub fn csharp_past_attributes(text: &str, from: usize) -> usize {
    let Ok(piece) = &*PIECE else {
        return past_trivia(text, from);
    };
    let mut at = from;
    loop {
        at = past_trivia(text, at);
        if !text[at..].starts_with('[') {
            return at;
        }
        let mut depth = 0i32;
        let mut end = at;
        loop {
            let Some(found) = piece.find_at(text, end) else {
                return at;
            };
            end = found.end();
            match found.as_str() {
                "[" => depth += 1,
                "]" => depth -= 1,
                _ => {}
            }
            if depth <= 0 {
                break;
            }
        }
        at = end;
    }
}
