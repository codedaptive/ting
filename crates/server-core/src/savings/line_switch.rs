pub fn line_switch(file: Option<bool>, tokens_saved_env: Option<&str>, session: &str) -> bool {
    file.unwrap_or(tokens_saved_env == Some("1") || !session.is_empty())
}
