//! cobol.ts:65-84 `terminateSqlIncludes`: a period after a one-line `EXEC SQL INCLUDE member END-EXEC`.

use super::js_view_of;
use ::regex::bytes::Regex;
use ::source_files::js::js_regex;
use std::borrow::Cow;
use std::sync::LazyLock;

static END_EXEC: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"(?i)END-EXEC", ""));
static TERMINATED: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"(?i)END-EXEC\s*\.", ""));
/// The include up to END-EXEC (group 1), then the blank or line end after it (group 2).
static INCLUDE_LINE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(
        r"(?i)^([ \t]*(?:[0-9]{6})?[ \t]+EXEC\s+SQL\s+INCLUDE\s+[A-Za-z0-9$#@-]+\s+END-EXEC)([ \t]|$)",
        "",
    )
});

/// DB2 writes `EXEC SQL INCLUDE member END-EXEC` with no sentence period, between paragraphs like a COPY, which
/// derails the grammar's sentences. On each `\n`-split line holding such an include and no `END-EXEC .`, the blank
/// after END-EXEC becomes a period, or a period is appended at the line's end: every other character keeps its
/// offset.
pub(crate) fn terminate_sql_includes(source: &str) -> String {
    source.split('\n').map(terminate_line).collect::<Vec<_>>().join("\n")
}

fn terminate_line(line: &str) -> Cow<'_, str> {
    let matches = |re: &LazyLock<Option<Regex>>, haystack: &[u8]| re.as_ref().is_some_and(|re| re.is_match(haystack));
    // END-EXEC is ASCII and a non-ASCII character is never ASCII in either encoding, so the raw bytes decide it.
    if !matches(&END_EXEC, line.as_bytes()) {
        return Cow::Borrowed(line);
    }
    let view = js_view_of(line);
    if matches(&TERMINATED, &view) {
        return Cow::Borrowed(line);
    }
    let Some(caps) = INCLUDE_LINE.as_ref().and_then(|re| re.captures(&view)) else {
        return Cow::Borrowed(line);
    };
    let (Some(head), Some(after)) = (caps.get(1), caps.get(2)) else {
        return Cow::Borrowed(line);
    };
    let units: Vec<u16> = line.encode_utf16().collect();
    let mut out = units[..head.end()].to_vec();
    out.push(u16::from(b'.'));
    if !after.is_empty() {
        out.extend_from_slice(&units[after.end()..]);
    }
    Cow::Owned(String::from_utf16_lossy(&out))
}
