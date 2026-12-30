//! Fixtures for the resolve unit tests: a node and a reference with the fields a test does not care about filled in,
//! and `DiskFake`, a context over in-memory disk files.

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use super::types::UnresolvedRef;
#[cfg(test)]
mod assert_source_reads;
#[cfg(test)]
pub(crate) use assert_source_reads::assert_source_reads;
pub mod declared;
mod directory_source;
pub use directory_source::DirectorySource;
pub mod source_ref;
#[cfg(test)]
pub mod disk_fake;
#[cfg(test)]
pub use disk_fake::DiskFake;
#[cfg(test)]
mod disk_fake_new;
mod temp_store;
pub use declared::declared;
pub use source_ref::source_ref;
pub use temp_store::TempStore;

/// A node with default flags; `start_line` is the only position a test sets.
pub fn node(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified_name: &str,
    file_path: &str,
    language: Language,
    start_line: u32,
) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: qualified_name.into(),
        file_path: file_path.into(),
        language,
        start_line,
        end_line: start_line + 10,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

/// A reference at line `line`, column 10.
pub fn uref(
    from: &str,
    name: &str,
    kind: ReferenceKind,
    file_path: &str,
    language: Language,
    line: u32,
) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: kind,
        line,
        column: 10,
        file_path: file_path.into(),
        language,
        candidates: None,
        row_id: None,
        name_tail: None,
    }
}

/// A `MemoryContext` holding the given nodes.
pub fn context_of(nodes: Vec<Node>) -> super::context::MemoryContext {
    let mut ctx = super::context::MemoryContext::default();
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// A `MemoryContext` whose files are on disk only (not indexed), with the given contents. A JSON file is written
/// with `serde_json::json!(...).to_string()`.
pub fn disk_context(files: &[(&str, String)]) -> super::context::MemoryContext {
    let mut ctx = super::context::MemoryContext::default();
    for (path, content) in files {
        ctx.add_disk_file(path, content);
    }
    ctx
}
