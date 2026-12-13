//! `strip_xml_comments`: the fork's `MyBatisExtractor.stripXmlComments`.

use ::source_files::js::blank_units;
use ::source_files::js::index_of;
use ::source_files::js::js_view;

/// `units` with every `<!-- … -->` comment blanked to spaces, its `\n` units kept, so offsets and line numbers still
/// map to the source as written; a comment with no `-->` runs to the end of the text. A `<![CDATA[ … ]]>` section
/// is skipped whole (an unclosed one to the end): a `<!--` inside it is SQL data, not a comment. A `\r` is blanked
/// like any other unit, as the fork blanks every unit but `\n`.
pub(crate) fn strip_xml_comments(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    let n = view.len();
    let mut i = 0;
    while i < n {
        if view[i..].starts_with(b"<![CDATA[") {
            i = index_of(&view, b"]]>", i + 9).map_or(n, |end| end + 3);
            continue;
        }
        if view[i..].starts_with(b"<!--") {
            let stop = index_of(&view, b"-->", i + 4).map_or(n, |end| end + 3);
            blank_units(&mut out, i, stop, b"\n");
            i = stop;
            continue;
        }
        i += 1;
    }
    out
}
