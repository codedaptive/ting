//! `is_erlang_app_file`: an OTP application resource file.

/// `<app>.app.src` or its compiled `<app>.app`, any case: Erlang terms the grammar parses as top-level expressions.
/// Routed by full suffix because the last-dot extension (`.src`) is far too generic for `EXTENSION_MAP`.
pub fn is_erlang_app_file(file_path: &str) -> bool {
    let lower = file_path.to_lowercase();
    lower.ends_with(".app") || lower.ends_with(".app.src")
}
