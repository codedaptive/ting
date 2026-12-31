const IGNORING: &str = "ccting: ignoring ~/.config/ccting/config.toml";

pub fn config_value(config: Option<&str>, key: &str) -> Result<Option<bool>, String> {
    let mut found = None;
    for (index, raw) in config.unwrap_or("").lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let unparsed = || format!("{IGNORING}: line {} does not parse", index + 1);
        let Some((name, value)) = line.split_once('=') else { return Err(unparsed()) };
        let name = name.trim();
        if !is_bare_key(name) {
            return Err(unparsed());
        }
        if name != "savings_line" {
            return Err(format!("{IGNORING}: unknown key {name}"));
        }
        let value = match value.trim() {
            "true" => true,
            "false" => false,
            _ => return Err(unparsed()),
        };
        if name == key {
            found = Some(value);
        }
    }
    Ok(found)
}

fn is_bare_key(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
