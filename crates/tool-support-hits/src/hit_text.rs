use tool_support_text::trim_js_whitespace;

/// Port of grep-core.ts `hitText` on a line's bytes, decoded lossily: drop one newline, JS-trim,
/// then retain at most 160 UTF-16 units. A split astral character leaves its high surrogate in
/// `cut_surrogate`, outside the UTF-8 text.
pub(crate) fn hit_text(line: &[u8]) -> (String, Option<u16>) {
    let raw = String::from_utf8_lossy(line);
    let text = trim_js_whitespace(raw.strip_suffix('\n').unwrap_or(&raw));
    let mut units: Vec<_> = text.encode_utf16().take(160).collect();
    let cut_surrogate = units.last().copied().filter(|unit| (0xd800..=0xdbff).contains(unit));
    if cut_surrogate.is_some() {
        units.pop();
    }
    (String::from_utf16_lossy(&units), cut_surrogate)
}
