//! Move composition-leading `&` onto an indented declaration's preceding type line.
//! The move preserves bytes and lines; CR stays before LF, and comments never swallow the moved token.

use extract_base_syntax::is_js_whitespace;
use regex::Regex;
use std::borrow::Cow;
use std::sync::LazyLock;

pub(crate) fn join_swift_composition_continuations(source: &str) -> Cow<'_, str> {
    static HEAD: LazyLock<Regex> = LazyLock::new(|| {
        // JavaScript's \w is ASCII; its \s includes BOM and excludes NEXT LINE.
        let space = r"[\t-\r \u{00a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]";
        Regex::new(
            &r"^[ \t]+(?:@[A-Za-z_0-9.]+(?:\([^)]*\))?\s*)*(?:[a-z]+(?:\([a-z]+\))?\s+)*(?:typealias|let|var)\s"
                .replace(r"\s", space),
        )
        .unwrap_or_else(|err| panic!("invalid Swift composition head regex: {err}"))
    });
    static CONTINUATION: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^([ \t]*)&([ \t]+)").unwrap_or_else(|err| panic!("invalid Swift composition continuation regex: {err}"))
    });
    if !source.contains('&') {
        return Cow::Borrowed(source);
    }
    let original: Vec<&str> = source.split('\n').collect();
    let mut lines: Vec<Cow<'_, str>> = original.iter().map(|line| Cow::Borrowed(*line)).collect();
    let mut changed = false;
    for i in 1..lines.len() {
        let Some(cont) = CONTINUATION.find(&lines[i]) else {
            continue;
        };
        if !lines[i][cont.end()..].chars().next().is_some_and(|c| !is_js_whitespace(c)) {
            continue;
        }
        let mut head = i - 1;
        while head > 0 && continuation(&CONTINUATION, original[head]) {
            head -= 1;
        }
        if !HEAD.is_match(original[head]) {
            continue;
        }
        let (body, cr) = lines[i - 1]
            .strip_suffix('\r')
            .map_or((lines[i - 1].as_ref(), ""), |body| (body, "\r"));
        if !body
            .bytes()
            .last()
            .is_some_and(|c| c.is_ascii_alphanumeric() || b"_>)]?!".contains(&c))
            || body.contains("//")
        {
            continue;
        }
        // All removed bytes are ASCII; non-ASCII identifiers remain on UTF-8 boundaries.
        let amp = lines[i].bytes().position(|c| c == b'&').unwrap_or(cont.start());
        let next = format!("{}{}", &lines[i][..amp], &lines[i][amp + 1..]);
        lines[i - 1] = Cow::Owned(format!("{body}&{cr}"));
        lines[i] = Cow::Owned(next);
        changed = true;
    }
    if changed {
        Cow::Owned(lines.join("\n"))
    } else {
        Cow::Borrowed(source)
    }
}

fn continuation(regex: &Regex, line: &str) -> bool {
    regex
        .find(line)
        .is_some_and(|prefix| line[prefix.end()..].chars().next().is_some_and(|c| !is_js_whitespace(c)))
}
