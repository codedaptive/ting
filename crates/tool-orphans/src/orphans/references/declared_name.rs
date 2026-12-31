//! `declared_name`: where a node writes its own name in its declaration.
//!
//! It reads the run's files, so it has no unit test: `zit_xiu_references_rust` and `zit_xiu_references_python`
//! (crates/ccting/tests/tools/xiu_references.rs) prove it through its `definition` and `test-name` places.

use super::super::file_text::file_text;
use super::super::run_state::RunState;
use super::super::OrphanNode;
use super::code_name_spans::code_name_spans;

/// The `(line, col, end_col)` of the first whole-identifier occurrence of `node`'s name in code at or after its start
/// (line and column) within its lines; None when its file cannot be read or holds none there.
pub(super) fn declared_name(st: &mut RunState<'_>, node: &OrphanNode) -> Option<(u32, u32, u32)> {
    let text = file_text(st, &node.path)?;
    code_name_spans(&text, &node.language, (node.start_line, node.end_line), &node.name)
        .into_iter()
        .find(|&(line, col, _)| line > node.start_line || col >= node.start_column)
}
