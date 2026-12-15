use std::path::Path;

pub(super) fn setting(path: &Path) -> Option<bool> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut setting = None;
    for line in text.lines() {
        let line = line.split('#').next()?.trim();
        if line.is_empty() {
            continue;
        }
        let value = line.split_once('=').and_then(|(key, value)| {
            (key.trim() == "savings_line").then(|| value.trim().parse::<bool>().ok()).flatten()
        });
        if value.is_none() || setting.is_some() {
            eprintln!("ccting: ignoring ~/.config/ccting/config.toml: expected one savings_line boolean");
            return None;
        }
        setting = value;
    }
    setting
}
