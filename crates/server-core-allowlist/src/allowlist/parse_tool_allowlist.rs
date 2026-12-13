//! A raw `CCTING_MCP_TOOLS` value read into tool names.

/// The tool names in `raw`: split on commas, each trimmed, empty entries dropped. None when nothing is left (an
/// empty or blank value, `,`): no allowlist. The fork's `parseToolAllowlist`.
pub fn parse_tool_allowlist(raw: &str) -> Option<Vec<String>> {
    let names: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect();
    (!names.is_empty()).then_some(names)
}
