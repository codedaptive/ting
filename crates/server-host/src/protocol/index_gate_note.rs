use super::CallReadiness;
use super::index_gate_note_in::index_gate_note_in;
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::ToolResult;
use crate::engine::Engine;
use std::path::Path;

pub(super) fn index_gate_note(
    engine: &Engine,
    project_path: &Path,
    anchor: &RepoAnchor,
    readiness: &mut CallReadiness,
    ask: bool,
) -> Option<ToolResult> {
    index_gate_note_in(engine, project_path, anchor, None, None, readiness, ask)
}
