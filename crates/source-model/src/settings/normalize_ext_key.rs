//! A custom extension key must name a final file extension, not a path or a multi-part suffix:
//! language detection consults only the final suffix, so multi-part keys cannot match.

use super::trim_config_string::trim_config_string;

pub(super) fn normalize_ext_key(raw: &str) -> Option<String> {
    let mut ext = trim_config_string(raw).to_lowercase();
    if ext.is_empty() {
        return None;
    }
    if !ext.starts_with('.') {
        ext.insert(0, '.');
    }
    let body = &ext[1..];
    if body.is_empty() || body.contains(['.', '/', '\\']) {
        return None;
    }
    Some(ext)
}
