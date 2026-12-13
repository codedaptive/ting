//! `symbol_lookup`: the nodes a Xiu answer's symbol argument names, as an id or as a name.
//!
//! It reads the index's store, so it has no unit test. The integration tests in
//! `crates/tool-symbol/tests/tool_symbol/xiu_symbol.rs` prove it through A1: `zit_symbol_id_and_qualified_name` (an id)
//! and `zit_symbol_candidates` (a name).

use crate::SymbolId;
use tool_support_lookup::{file_symbol_nodes, find_all_symbols, SymbolMatches};
use tool_support_project::IndexedProject;

/// With `id` (the query read as an id by `id_file`, server spec rule 34): the id's file's indexed symbols whose
/// stored qualified name is the id's, as the index holds them (a recorded file gone from disk still gives its
/// nodes), with no note; a file the index has no record for yet gives no nodes. Without it, `query` is a bare or
/// qualified name, looked up as the other symbol tools look one up (`find_all_symbols`), note included.
pub fn symbol_lookup(project: &IndexedProject, query: &str, id: Option<&SymbolId>) -> SymbolMatches {
    match id {
        Some(id) => SymbolMatches {
            nodes: file_symbol_nodes(project.graph(), &id.file)
                .into_iter()
                .filter(|node| node.qualified_name == id.qualified_name)
                .collect(),
            note: String::new(),
        },
        None => find_all_symbols(project, query),
    }
}
