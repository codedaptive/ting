use super::config_value;
use std::io::Write;
use std::path::Path;

pub fn savings_line_setting(
    xdg_config_home: Option<&str>,
    home: Option<&Path>,
    warn: &mut dyn Write,
) -> Option<bool> {
    let base = match xdg_config_home.map(Path::new).filter(|p| p.is_absolute()) {
        Some(path) => path.to_path_buf(),
        None => home?.join(".config"),
    };
    let text = std::fs::read_to_string(base.join("ccting/config.toml")).ok()?;
    config_value(Some(&text), "savings_line").unwrap_or_else(|warning| {
        let _ = writeln!(warn, "{warning}");
        None
    })
}
