use crate::Syntax;

pub(crate) fn skipped(text: &str, syntax: Syntax) -> Option<&str> {
    if let Some(rest) = comment(text) {
        return Some(rest);
    }
    match syntax {
        Syntax::Rust => rust_literal(text),
        Syntax::Swift => swift_literal(text),
    }
}

fn comment(text: &str) -> Option<&str> {
    if text.starts_with("//") {
        return Some(&text[text.find('\n').unwrap_or(text.len())..]);
    }
    let mut rest = text.strip_prefix("/*")?;
    let mut depth = 1;
    while let Some(i) = rest.find(['/', '*']) {
        rest = &rest[i..];
        if let Some(after) = rest.strip_prefix("/*") {
            depth += 1;
            rest = after;
        } else if let Some(after) = rest.strip_prefix("*/") {
            depth -= 1;
            if depth == 0 {
                return Some(after);
            }
            rest = after;
        } else {
            rest = &rest[1..];
        }
    }
    Some("")
}

fn rust_literal(text: &str) -> Option<&str> {
    let body = text.strip_prefix(['b', 'c']).unwrap_or(text);
    if let Some(raw) = body.strip_prefix('r') {
        let start = raw.trim_start_matches('#');
        let end = &raw[..raw.len() - start.len()];
        let mut rest = start.strip_prefix('"')?;
        while let Some((_, after)) = rest.split_once('"') {
            if let Some(tail) = after.strip_prefix(end) {
                return Some(tail);
            }
            rest = after;
        }
        return Some("");
    }
    if let Some(chars) = body.strip_prefix('\'') {
        if !chars.starts_with('\\') {
            return chars[chars.chars().next()?.len_utf8()..].strip_prefix('\'');
        }
        return Some(quoted(chars, '\''));
    }
    Some(quoted(body.strip_prefix('"')?, '"'))
}

fn quoted(mut rest: &str, delimiter: char) -> &str {
    while let Some(i) = rest.find([delimiter, '\\']) {
        if rest[i..].starts_with(delimiter) {
            return &rest[i + 1..];
        }
        rest = &rest[i + 1..];
        rest = &rest[rest.chars().next().map_or(0, char::len_utf8)..];
    }
    ""
}

struct StringFrame<'a> {
    hashes: &'a str,
    quotes: &'a str,
    parens: usize,
}

fn opening(text: &str) -> Option<(StringFrame<'_>, &str)> {
    let start = text.trim_start_matches('#');
    let quotes = if start.starts_with("\"\"\"") {
        "\"\"\""
    } else {
        "\""
    };
    let frame = StringFrame {
        hashes: &text[..text.len() - start.len()],
        quotes,
        parens: 0,
    };
    Some((frame, start.strip_prefix(quotes)?))
}

fn interpolation<'a>(
    frame: &mut StringFrame<'a>,
    parents: &mut Vec<StringFrame<'a>>,
    rest: &'a str,
    ch: char,
) -> &'a str {
    if let Some(after) = comment(rest) {
        return after;
    }
    if let Some((nested, after)) = opening(rest) {
        parents.push(std::mem::replace(frame, nested));
        return after;
    }
    match ch {
        '(' => frame.parens += 1,
        ')' => frame.parens -= 1,
        _ => {}
    }
    &rest[ch.len_utf8()..]
}

fn swift_literal(text: &str) -> Option<&str> {
    let (mut frame, mut rest) = opening(text)?;
    let mut parents = Vec::new();
    while let Some(ch) = rest.chars().next() {
        if frame.parens > 0 {
            rest = interpolation(&mut frame, &mut parents, rest, ch);
            continue;
        }
        if let Some(after) = rest
            .strip_prefix(frame.quotes)
            .and_then(|s| s.strip_prefix(frame.hashes))
        {
            let Some(parent) = parents.pop() else {
                return Some(after);
            };
            frame = parent;
            rest = after;
            continue;
        }
        rest = &rest[ch.len_utf8()..];
        if ch == '\\' {
            if let Some(after) = rest.strip_prefix(frame.hashes) {
                frame.parens = usize::from(after.starts_with('('));
                rest = &after[after.chars().next().map_or(0, char::len_utf8)..];
            }
        }
    }
    Some("")
}
