use ::tool_support::registry::ProjectTool;

/// Serves grep-mcp.ts `handleGrepTool` through project admission and its nearest-index root rule (the
/// CLI-chosen root, when the session has one, replaces it).
pub struct GrepTool {
    pub project: ProjectTool,
}
