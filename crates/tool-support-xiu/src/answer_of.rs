//! `answer_of`: one matched node as a Xiu symbol answer, read from its file on disk.
//!
//! It reads files on disk and the index's store, so it has no unit test. The integration tests in
//! `crates/tool-symbol/tests/tool_symbol/xiu_symbol.rs` prove it through A1: `zit_symbol_single_match`,
//! `zit_symbol_candidates`, `zit_symbol_stale_caught_up`, `zit_symbol_stale_past_bound` and
//! `zit_symbol_non_utf8_raw_offsets`.

use crate::{file_stale, symbol_answer_of, SymbolAnswer};
use graph::disk::path_within_root;
use server_core::projects::ProjectHandle;
use shared::Node;
use tool_support_project::IndexedProject;
use tool_support_revision::bytes_hash;

/// `node`'s answer from one read of its file on disk: the hash, byte span and, when `with_source`, the source all
/// come from the same bytes. A file stale against its record gives `symbol_answer_of`'s stale answer, with no lines,
/// bytes or source. None when the file is not on disk inside the root or cannot be read.
pub fn answer_of(project: &IndexedProject, node: &Node, with_source: bool) -> Option<SymbolAnswer> {
    let path = path_within_root(project.root(), &node.file_path)?;
    let bytes = std::fs::read(&path).ok()?;
    let fresh = !file_stale(project, &node.file_path, &path);
    Some(symbol_answer_of(node, fresh.then_some(bytes.as_slice()), &bytes_hash(&bytes), with_source))
}
