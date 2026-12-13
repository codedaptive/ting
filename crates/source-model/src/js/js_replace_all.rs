//! `js_replace_all`: JavaScript's `text.replace(/…/g, fn)` on a UTF-16 string.

use regex::bytes::Regex;

use super::js_view;

/// `units` with every match of `re` (a `js_regex`, run on the string's `js_view`) replaced by what `with` makes of
/// the matched units, left to right and without overlap, as `String.prototype.replace` does with a global pattern.
pub fn js_replace_all(units: &[u16], re: &Regex, mut with: impl FnMut(&[u16]) -> Vec<u16>) -> Vec<u16> {
    let view = js_view(units);
    let mut out = Vec::with_capacity(units.len());
    let mut last = 0;
    for m in re.find_iter(&view) {
        out.extend_from_slice(&units[last..m.start()]);
        out.extend(with(&units[m.start()..m.end()]));
        last = m.end();
    }
    out.extend_from_slice(&units[last..]);
    out
}
