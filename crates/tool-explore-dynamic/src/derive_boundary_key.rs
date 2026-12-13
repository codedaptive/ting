//! Derive keys from original source at offsets matched in the blanked source.
use crate::single_string_literal;
use regex::Regex;
pub(super) fn derive_boundary_key(form: &str, original: &str) -> Result<Option<(String, bool)>, regex::Error> {
    let key = match form {
        "computed-call" => {
            let inner =
                original.split_once('[').and_then(|(_, tail)| tail.rsplit_once(']').map(|(inner, _)| inner));
            match inner {
                Some(inner) => single_string_literal(inner)?,
                None => None,
            }
        }
        "ruby-send" => Regex::new(r":([A-Za-z0-9_]+)")?.captures(original).map(|c| c[1].into()),
        "php-dynamic" | "reflection" => single_string_literal(original)?,
        "typed-bus" => Regex::new(r"new\s+([A-Z][A-Za-z0-9_]*)$")?.captures(original).map(|c| c[1].into()),
        "selector" => Regex::new(r"#selector\s*\(\s*([A-Za-z0-9_.]+)")?
            .captures(original)
            .and_then(|c| c[1].rsplit('.').next().map(str::to_string)),
        _ => None,
    };
    Ok(key.map(|key| (key, form == "typed-bus")))
}
