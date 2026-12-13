//! `utf16_prefix_lossy`: the start of a string, measured as JavaScript measures it, as an owned string.

/// The first `units` UTF-16 code units of `text`: JavaScript's `text.slice(0, units)`. Unlike `shared::utf16_prefix`,
/// which returns a `&str` and leaves out a surrogate pair the limit would split, a split pair leaves U+FFFD here
/// (JavaScript keeps the lone surrogate).
pub fn utf16_prefix_lossy(text: &str, units: usize) -> String {
    String::from_utf16_lossy(&text.encode_utf16().take(units).collect::<Vec<_>>())
}
