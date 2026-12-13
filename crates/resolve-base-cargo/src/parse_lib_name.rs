//! `parse_lib_name`: a manifest's `[lib]` name.

/// The quoted value of a `name = "…"` (or `'…'`) line; `None` for any other key or an unquoted value.
fn name_value(line: &str) -> Option<&str> {
    let (key, value) = line.split_once('=')?;
    if key.trim() != "name" {
        return None;
    }
    let value = value.trim_start();
    let quote = value.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let rest = &value[1..];
    rest.find(quote).map(|end| &rest[..end])
}

/// The trimmed `name` of a manifest's `[lib]` section; `None` without a `[lib]` section or a non-empty name in it.
/// The section ends at the next header line of any kind, an array table (`[[bin]]`) included, so a `[[bin]]` name is
/// never read as the library's.
pub fn parse_lib_name(cargo_toml: &str) -> Option<String> {
    let mut lines = cargo_toml.lines().map(str::trim);
    lines.find(|line| *line == "[lib]")?;
    lines
        .take_while(|line| !(line.starts_with('[') && line.ends_with(']')))
        .find_map(name_value)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(String::from)
}
