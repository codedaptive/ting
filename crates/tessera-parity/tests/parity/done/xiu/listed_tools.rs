//! The tool names `botlink list` shows.
use serde_json::Value;

/// Each `tools[].name` of `{"tools":[{"name":...},...]}`, in order. Stdout without a `tools` array is an error.
pub fn listed_tools(stdout: &str) -> Result<Vec<String>, String> {
    let list: Value = serde_json::from_str(stdout).map_err(|e| format!("list.json is not JSON ({e})"))?;
    let tools = list["tools"].as_array().ok_or("list.json has no tools array")?;
    Ok(tools.iter().filter_map(|tool| tool["name"].as_str().map(str::to_string)).collect())
}
