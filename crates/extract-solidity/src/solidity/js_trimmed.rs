//! JavaScript's `String.prototype.trim`, which the fork applies to statement and declaration text; its whitespace
//! set is not Rust's `str::trim` (it adds U+FEFF and drops U+0085).

use ::source_model::js::js_trim_units;

pub(crate) fn js_trimmed(text: &str) -> String {
    String::from_utf16_lossy(js_trim_units(&text.encode_utf16().collect::<Vec<_>>()))
}
