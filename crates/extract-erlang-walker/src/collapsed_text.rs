//! Erlang signatures collapse JavaScript whitespace before their UTF-16 length cap.

use ::source_files::js::is_js_space;
use ::source_files::js::js_trim_units;
use ::source_files::js::js_view;

pub(crate) fn collapsed_text(text: &str, limit: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let trimmed = js_trim_units(&units);
    let mut collapsed = Vec::new();
    let mut whitespace = false;
    for (&unit, byte) in trimmed.iter().zip(js_view(trimmed)) {
        if is_js_space(byte) {
            if !whitespace {
                collapsed.push(u16::from(b' '));
            }
            whitespace = true;
        } else {
            collapsed.push(unit);
            whitespace = false;
        }
    }
    ::kernel::textutil::slice_utf16(&String::from_utf16_lossy(&collapsed), limit).0
}
