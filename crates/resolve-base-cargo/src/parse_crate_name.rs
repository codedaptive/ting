//! `parse_crate_name`: the name code uses for a manifest's crate.

use super::parse_lib_name::parse_lib_name;
use super::parse_package_name::parse_package_name;

/// The crate's name as code writes it: the `[lib]` name when set, else the `[package]` name with `-` as `_`; `None`
/// when neither is set or both are empty.
pub fn parse_crate_name(cargo_toml: &str) -> Option<String> {
    parse_lib_name(cargo_toml).or_else(|| {
        parse_package_name(cargo_toml)
            .filter(|name| !name.is_empty())
            .map(|name| name.replace('-', "_"))
    })
}
