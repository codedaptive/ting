//! JavaScript's `String.prototype.trim` on Rust text, as nix.ts trims node text and parameter text.

use ::source_model::js::js_trim_units;

/// `text` without the leading and trailing whitespace JavaScript's `trim` removes (U+FEFF and the Unicode spaces
/// included, U+0085 kept, unlike `str::trim`).
pub fn js_trimmed(text: &str) -> String {
    String::from_utf16_lossy(js_trim_units(&text.encode_utf16().collect::<Vec<_>>()))
}
