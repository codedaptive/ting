//! `parse_workspace_members`: a root manifest's `[workspace] members`.

use super::extract_quoted_values::extract_quoted_values;
use super::get_array_value::get_array_value;
use super::get_section::get_section;

/// The entries of the `members` array of a manifest's `[workspace]` section, as written (globs too); empty when it
/// has none (the fork's `parseWorkspaceMembers`).
pub fn parse_workspace_members(cargo_toml: &str) -> Vec<String> {
    get_section(cargo_toml, "workspace")
        .and_then(|section| get_array_value(&section, "members"))
        .map(|list| extract_quoted_values(&list))
        .unwrap_or_default()
}
