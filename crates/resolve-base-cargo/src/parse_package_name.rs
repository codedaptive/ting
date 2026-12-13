//! `parse_package_name`: a manifest's `[package]` name.

use std::sync::OnceLock;

use regex::Regex;

use super::get_section::get_section;

fn name_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"name\s*=\s*["']([^"'\n]+)["']"#).expect("literal regex"))
}

/// The `name` of a manifest's `[package]` section, wherever the section writes it (after a `categories = [ … ]` too),
/// trimmed (the fork's `parsePackageName`); `None` without a `[package]` section or a name in it.
pub fn parse_package_name(cargo_toml: &str) -> Option<String> {
    let section = get_section(cargo_toml, "package")?;
    let name = name_re().captures(&section)?.get(1)?;
    Some(name.as_str().trim().to_string())
}
