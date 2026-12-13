//! `format_refusal`: the guidance that refuses a `format` argument other than `text` or `json`.

/// `✗ format must be text or json, got "<format>"` for a string `format` (`Some`), or `✗ format must be text or
/// json.` for a value that is not a string (`None`).
pub fn format_refusal(got: Option<&str>) -> String {
    match got {
        Some(format) => format!("✗ format must be text or json, got \"{format}\""),
        None => "✗ format must be text or json.".to_string(),
    }
}
