//! `parse_extraction_version`: the stored extraction version stamp as a number.

/// The fork's `parseInt(ev, 10)` then `Number.isFinite` (`4fdda779`, `src/index.ts`:2197-2202): leading whitespace
/// skipped, an optional sign, then the leading decimal digits; no digits is `None`. A digit run past `i64` is `None`
/// too, where the fork would keep an imprecise float; no extraction version comes near that.
pub(crate) fn parse_extraction_version(raw: Option<&str>) -> Option<i64> {
    // JS whitespace includes the byte order mark, which `char::is_whitespace` does not.
    let text = raw?.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    let sign_len = text.len() - unsigned.len();
    let digits = unsigned.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    text[..sign_len + digits].parse().ok()
}
