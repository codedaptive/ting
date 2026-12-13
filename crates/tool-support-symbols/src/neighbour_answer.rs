//! `neighbour_answer`: the answer of `callers` and `callees`.

use std::cell::RefCell;

use crate::neighbour_answer_noting::neighbour_answer_noting;
use crate::neighbour_side::NeighbourSide;
use serde_json::{Map, Value};
use server_core::protocol::ToolResult;
use tool_support_project::IndexedProject;

/// The callers or callees answer of `neighbour_answer_noting`, for a caller that keeps no tokens-saved estimate:
/// the files it shows are noted into a list no one reads.
pub fn neighbour_answer(project: &IndexedProject, args: &Map<String, Value>, side: NeighbourSide) -> ToolResult {
    neighbour_answer_noting(project, args, side, &RefCell::default())
}
