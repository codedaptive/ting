pub fn safe_session_key(raw: &str) -> Option<&str> {
    if raw.is_empty() || raw.contains(['/', '\\', ':', '\0']) || raw.contains("..") {
        return None;
    }
    Some(raw)
}
