//! `js_length`: a string's JavaScript `.length`.

/// The number of UTF-16 code units in `s`, which is what the fork's length thresholds count (an astral character
/// is two, an accented letter one).
pub fn js_length(s: &str) -> usize {
    s.encode_utf16().count()
}
