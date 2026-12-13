//! `behind`: whether a catch-up may change a Xiu symbol answer.
//!
//! It reads files on disk and the index's store, so it has no unit test. The integration tests in
//! `crates/tool-symbol/tests/tool_symbol/xiu_symbol.rs` prove it through A1: `zit_symbol_stale_caught_up`,
//! `zit_symbol_stale_past_bound`, the `id_catchup_rows!` tests (`zit_symbol_id_indexed_*`, `zit_symbol_id_new_file_*`),
//! `zit_symbol_missing_bare_name_does_not_catch_up`, `zit_symbol_id_deleted_caught_up` and
//! `zit_symbol_id_deleted_past_bound`.

use crate::{file_stale, SymbolId};
use graph::disk::path_within_root;
use server_core::projects::ProjectHandle;
use shared::Node;
use std::path::PathBuf;
use tool_support_project::IndexedProject;

/// True when a catch-up may change the answer: a matched node's file is gone from disk or stale against its record,
/// or the id's file is gone from disk or stale (`is_stale` counts a file with no record as stale).
pub fn behind(project: &IndexedProject, nodes: &[Node], id_file: Option<&(SymbolId, Option<PathBuf>)>) -> bool {
    let gone_or_stale =
        |rel: &str, path: Option<&PathBuf>| path.map_or(true, |path| file_stale(project, rel, path));
    nodes
        .iter()
        .any(|node| gone_or_stale(&node.file_path, path_within_root(project.root(), &node.file_path).as_ref()))
        || id_file.is_some_and(|(id, path)| gone_or_stale(&id.file, path.as_ref()))
}
