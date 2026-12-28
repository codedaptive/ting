// codechi:test zut
use super::status_tool::StatusTool;
use crate::handlers::status::{handle_status, status_definition, StatusLineage};
use ::server_core::protocol::Tool;
use ::tool_support::registry::project_tool::ProjectTool;

#[test]
fn the_status_tool_never_asks_for_a_queued_job() {
    let tool = StatusTool {
        project: ProjectTool {
            name: "status",
            definition: status_definition,
            answer: |project, args, mismatch| handle_status(project, args, mismatch, StatusLineage::NotRead),
            worktree_notice: false,
        },
    };
    assert_eq!(tool.name(), "status");
    assert!(!tool.asks_for_queued_job());
}
