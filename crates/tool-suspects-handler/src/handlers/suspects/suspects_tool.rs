//! `SuspectsTool`: the server's `suspects` tool.

use ::tool_support::registry::ProjectTool;

/// Serves `handle_suspects` (fork extension.ts `suspectsTool.handle`) through project admission. Suspects has no
/// nearest-root rule: the fork answers from the project root `getCodeGraph` resolved.
pub struct SuspectsTool {
    pub project: ProjectTool,
}
