//! `id_file`: the file a symbol id names, when a Xiu answer's symbol argument is one.
//!
//! It reads the index's store and the disk, so it has no unit test. The integration tests in
//! `crates/tool-symbol/tests/tool_symbol/xiu_symbol.rs` prove it through A1: `zit_symbol_id_and_qualified_name`,
//! `zit_symbol_id_dot_relative_reads_as_name`, `zit_symbol_id_absolute_reads_as_name` and `zit_symbol_id_unindexed_file`.

use crate::{root_relative, SymbolId};
use graph::disk::path_within_root;
use server_core::projects::ProjectHandle;
use std::path::PathBuf;
use tool_support_project::IndexedProject;

/// `query` read as an id and the real path of the file it names. An id's file part is the index's own key, the
/// repo-relative `/`-separated path, since ids come back unchanged (server spec rule 34). So it is an id when it
/// parses as `<path>::<qualified name>` and either the index has a record for exactly that path (the path is None
/// when that file is gone from disk), or the path is a file on disk inside the root written in that same form, so a
/// file written after the last sync still names a file to catch up or to call not indexed (rules 35, 36). Anything
/// else reads as a name: `./src/a.rs::alpha`, an absolute path, or a qualified name such as `Widget::work`.
pub fn id_file(project: &IndexedProject, query: &str) -> Option<(SymbolId, Option<PathBuf>)> {
    let id = SymbolId::parse(query)?;
    let root = project.root();
    let path = path_within_root(root, &id.file);
    if matches!(project.graph().store().file_by_path(&id.file), Ok(Some(_))) {
        return Some((id, path));
    }
    let path = path?;
    let real_root = std::fs::canonicalize(root).ok()?;
    (root_relative(&real_root, &path).as_deref() == Some(id.file.as_str())).then_some((id, Some(path)))
}
