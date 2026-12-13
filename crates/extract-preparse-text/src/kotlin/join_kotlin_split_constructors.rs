//! `join_kotlin_split_constructors`: the fork's `joinKotlinSplitConstructors` (`languages/kotlin.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::index_of;
use ::source_files::js::js_regex;
use ::source_files::js::js_view;

/// The fork's `SPLIT_PRIMARY_CONSTRUCTOR`: a class head ending its line (comment lines may follow), then the
/// constructor's modifiers, annotations and keyword (group 2). `regex` has no lookaround, so the fork's trailing
/// `(?=\s*\()` is matched as part of the pattern instead; the matches are still the fork's, as each starts at a
/// `class` and none can start inside that `\s*(`.
static SPLIT_PRIMARY_CONSTRUCTOR: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(
        concat!(
            r"(\bclass\s+[A-Za-z_]\w*(?:\s*<[^<>{}]*(?:<[^<>{}]*>[^<>{}]*)*>)?[ \t]*\r?\n(?:[ \t]*//[^\n]*\n)*[ \t]*)",
            r"((?:(?:public|private|protected|internal|actual|expect)\s+|@[\w.]+(?:\([^)]*\))?\s+)*constructor)",
            r"\s*\(",
        ),
        "",
    )
});

/// Blank the modifiers and keyword of a primary constructor written on the line after its class name
/// (`expect open class ByteString` / `internal constructor(data: ByteArray) : Comparable<ByteString> {`, as okio and
/// Kotlin Multiplatform code write it). The grammar reads the two lines as two statements and drops the class;
/// `(data: ByteArray) : …` parses as its primary constructor, keeping the class, its supertypes and every offset.
/// Only the constructor's visibility is lost.
pub fn join_kotlin_split_constructors(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    let view = js_view(units);
    if index_of(&view, b"constructor", 0).is_none() {
        return out;
    }
    let Some(re) = SPLIT_PRIMARY_CONSTRUCTOR.as_ref() else {
        return out;
    };
    for ctor in re.captures_iter(&view).filter_map(|caps| caps.get(2)) {
        out[ctor.range()].fill(u16::from(b' '));
    }
    out
}
