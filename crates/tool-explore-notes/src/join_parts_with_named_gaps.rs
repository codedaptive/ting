//! Gap names spend only spare metadata room; they never displace selected source.
use crate::{format_gap_marker, symbols_between_ranges, ElidedSymbolRef};
use search::search::js_length;
use tool_explore_source::SourcePart;
pub fn join_parts_with_named_gaps(
    path: &str,
    parts: &[SourcePart],
    nodes: &[ElidedSymbolRef],
    spare_chars: Option<usize>,
) -> String {
    let Some(first) = parts.first() else {
        return String::new();
    };
    let mut out = first.text.clone();
    let mut spare = spare_chars.unwrap_or(usize::MAX);
    let bare = format_gap_marker(path, &[]);
    for pair in parts.windows(2) {
        let named =
            format_gap_marker(path, &symbols_between_ranges(nodes, pair[0].range.end, pair[1].range.start));
        let extra = js_length(&named).saturating_sub(js_length(&bare));
        if extra <= spare {
            out.push_str(&named);
            spare -= extra;
        } else {
            out.push_str(&bare);
        }
        out.push_str(&pair[1].text);
    }
    out
}
