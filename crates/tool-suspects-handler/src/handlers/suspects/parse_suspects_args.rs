use super::default_max_edges::DEFAULT_MAX_EDGES;
use super::mcp_default_limit::MCP_DEFAULT_LIMIT;
use super::parse_edges::parse_edges;
use super::parse_limit::parse_limit;
use super::suspects_args::SuspectsArgs;
use super::suspects_format::SuspectsFormat;
use ::tool_support::handlers::format_refusal;
use serde_json::{Map, Value};

/// Checks a `suspects` call's arguments in the fork's order, giving the first refusal's text.
///
/// JSON null counts as absent for every key; an absent key takes its default.
pub fn parse_suspects_args(args: &Map<String, Value>) -> Result<SuspectsArgs, String> {
    let arg = |key: &str| args.get(key).filter(|v| !v.is_null());
    let project_path = match arg("projectPath") {
        None => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return Err("✗ projectPath must be a string path to the project.".to_string()),
    };
    let limit = match arg("limit") {
        None => Some(MCP_DEFAULT_LIMIT),
        Some(v) => parse_limit(v).map_err(|_| "✗ limit must be a positive integer or \"all\".".to_string())?,
    };
    let max_edges_per_target = match arg("maxEdgesPerTarget") {
        None => DEFAULT_MAX_EDGES,
        Some(v) => parse_edges(v).map_err(|_| "✗ maxEdgesPerTarget must be a non-negative integer.".to_string())?,
    };
    let format = match arg("format").map(Value::as_str) {
        None | Some(Some("text")) => SuspectsFormat::Text,
        Some(Some("json")) => SuspectsFormat::Json,
        Some(_) => return Err(format_refusal(None)),
    };
    Ok(SuspectsArgs { project_path, limit, max_edges_per_target, format })
}
