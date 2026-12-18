use ::server_core::protocol::ToolResult;
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub struct CalledTool {
    pub result: ToolResult,
    pub rebuild_in_progress: bool,
    pub building: Option<PathBuf>,
    pub queue_place: Option<u32>,
}
