//! cobol.ts:451-484 `preParse`: a free-format file shifted into the grammar's fixed-format code area.

use super::{js_view_of, terminate_sql_includes};
use ::regex::bytes::Regex;
use ::source_files::js::js_regex;
use std::sync::LazyLock;

/// A decisive line: a division header, PROGRAM-ID or a level-number entry, after its indentation (group 1).
static MARKER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(r"(?i)^([ \t]*)(IDENTIFICATION\s+DIVISION|ID\s+DIVISION|PROGRAM-ID\b|\d{2}[ \t]+[A-Za-z])", "")
});
/// Columns 1-7 (sequence area and indicator) that a free-format line is shifted past.
const SHIFT: &str = "       ";
/// In line 1's sequence area, tells the scanner to lift the column-72 right margin: free-format lines run past
/// it, and cutting them there would corrupt strings and statements.
const WIDE: &str = "CGWIDE ";

/// The grammar reads fixed format (sequence area 1-6, indicator 7, code 8-72). When the first decisive line
/// (lines split on `\r?\n`) starts before column 8 the file is free-format: line 1 gains the `CGWIDE ` prefix and
/// every other non-empty `\n`-split line seven spaces, so line numbers hold and columns drift by 7. A
/// sequence-numbered fixed file never matches, its columns 1-6 being digits. Either way, SQL includes are then
/// terminated (`terminate_sql_includes`).
pub(crate) fn cobol_pre_parse(source: &str) -> String {
    if !is_free_format(source) {
        return terminate_sql_includes(source);
    }
    let shifted: Vec<String> = source
        .split('\n')
        .enumerate()
        .map(|(i, line)| match (i, line.is_empty()) {
            (0, _) => format!("{WIDE}{line}"),
            (_, true) => String::new(),
            (_, false) => format!("{SHIFT}{line}"),
        })
        .collect();
    terminate_sql_includes(&shifted.join("\n"))
}

fn is_free_format(source: &str) -> bool {
    let Some(marker) = MARKER.as_ref() else {
        return false;
    };
    source
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .find_map(|line| marker.captures(&js_view_of(line)).and_then(|caps| caps.get(1)).map(|indent| indent.len()))
        .is_some_and(|indent| indent < SHIFT.len())
}
