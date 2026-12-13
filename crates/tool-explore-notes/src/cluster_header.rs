//! A cluster section's header lists fewer names when it must fit a length, so an overrun is paid from names, not source.
use crate::{bias_header_symbols, file_section_header, ElidedSymbolRef};
use search::search::js_length;

/// The header for `path` listing up to `cap` names (elided symbols first, then by frequency) with a `+N more` tail.
/// With `max_len`, the largest name count whose header is at most `max_len` UTF-16 units; never fewer than one name.
pub fn cluster_header(
    path: &str,
    symbols: &[String],
    elided: &[ElidedSymbolRef],
    cap: usize,
    max_len: Option<usize>,
) -> String {
    let mut c = cap;
    loop {
        let names = bias_header_symbols(symbols, elided, c);
        let mut suffix = names.shown.join(", ");
        if names.omitted > 0 {
            suffix.push_str(&format!(", +{} more", names.omitted));
        }
        let header = file_section_header(path, &suffix);
        if c <= 1 || max_len.is_none_or(|max| js_length(&header) <= max) {
            return header;
        }
        c -= 1;
    }
}
