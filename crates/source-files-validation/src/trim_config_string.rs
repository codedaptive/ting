//! Configuration strings use JavaScript trim, not Rust's different Unicode whitespace set.

use source_files_js::js_trim_units;

pub(super) fn trim_config_string(text: &str) -> String {
    String::from_utf16_lossy(js_trim_units(&text.encode_utf16().collect::<Vec<_>>()))
}
