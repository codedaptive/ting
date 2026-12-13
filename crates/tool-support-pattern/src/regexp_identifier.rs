use regex::Regex;
use std::sync::OnceLock;

/// V8 `IsIdentifierStart`/`IsIdentifierPart` for grep-core.ts's capture names.
pub(super) fn regexp_identifier(c: char, start: bool) -> bool {
    static START: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
    static PART: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();
    let pattern = if start {
        START.get_or_init(|| Regex::new(r"\A[$_\p{ID_Start}]\z"))
    } else {
        PART.get_or_init(|| Regex::new(r"\A[$_\u{200c}\u{200d}\p{ID_Continue}]\z"))
    };
    pattern.as_ref().is_ok_and(|pattern| pattern.is_match(c.encode_utf8(&mut [0; 4])))
}
