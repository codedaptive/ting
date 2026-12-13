//! `dfm_object`: the fork's component-declaration pattern (`dfm-extractor.ts` `objectPattern`).

use super::space_end;
use ::source_files::js::word_end;
use std::ops::Range;

/// The keywords that open a component block; the pattern is case-sensitive.
const KEYWORDS: [&[u8]; 3] = [b"object", b"inherited", b"inline"];

/// The component name and type offsets of a DFM line (a `js_view`) that
/// `/^\s*(object|inherited|inline)\s+(\w+)\s*:\s*(\w+)/` matches, or None. The pattern has no end anchor, so
/// anything may follow the type name. Each run is greedy and none can give back a unit the next part could use
/// (`\w`, `\s` and `:` are disjoint), so a single forward scan matches as the regex does.
pub(crate) fn dfm_object(line: &[u8]) -> Option<(Range<usize>, Range<usize>)> {
    let at = space_end(line, 0);
    let keyword_end = at + KEYWORDS.iter().find(|k| line[at..].starts_with(k))?.len();
    let name_start = space_end(line, keyword_end);
    let name_end = word_end(line, name_start);
    if name_start == keyword_end || name_end == name_start {
        return None;
    }
    let colon = space_end(line, name_end);
    if line.get(colon) != Some(&b':') {
        return None;
    }
    let type_start = space_end(line, colon + 1);
    let type_end = word_end(line, type_start);
    (type_end > type_start).then_some((name_start..name_end, type_start..type_end))
}
