//! Normalize synthesized condition labels; verbatim source spans keep disk bytes, while adaptive signatures are trimmed.
use shared_text::is_js_whitespace;
use search_text::js_length;
pub(crate) fn branch_written_condition(source: &str) -> String {
    let text = source.split(is_js_whitespace).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    if matches!(text.as_str(), "let" | "var" | "case" | "try" | "await" | "guard" | "if" | "else" | "some" | "any")
    {
        return String::new();
    }
    // The pinned label keeps 79 UTF-16 units and one ellipsis, not 79 Unicode scalar values.
    if js_length(&text) > 80 {
        return format!("{}…", String::from_utf16_lossy(&text.encode_utf16().take(79).collect::<Vec<_>>()));
    }
    text
}
