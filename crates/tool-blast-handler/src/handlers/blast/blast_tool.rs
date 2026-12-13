//! `BlastTool`: the server's `blast` tool.

use ::tool_support::registry::ProjectTool;

/// Serves `handle_blast` (fork extension.ts `blastTool.handle`) through project admission. Blast has no
/// nearest-root rule: the fork answers from the project root `getCodeGraph` resolved.
pub struct BlastTool {
    pub project: ProjectTool,
}
