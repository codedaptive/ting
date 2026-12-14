//! Fixtures for the framework tests. `project` runs files through an explicit test composition of the parsing kernel's
//! extractor, the framework extraction (`extract_frameworks`), the driver and the edge writer; it is not the product's
//! build path: product extraction/sync integration is outside this composition. `fake` is a configurable framework
//! for the driver's contracts; `store` composes `StoreBatch` and `resolve_store_references` with framework extraction.
//! `workspace` writes a Cargo workspace (root manifest, member manifests, a module node per crate library) for the Rust
//! framework's crate map, and `crate_dir` reads back the crate a name resolves to. Test-only: no product code lives here.
//!
//! Objective-C is not bound by the kernel here, so Objective-C nodes and their references are modelled by hand
//! (`hand_node`, `Project::objc_call`, `store_run_with_refs`) and carry `Language::Objc`: the label says what they are,
//! not what a parser saw.

mod built;
mod fake;
mod project;
mod store;
mod workspace;

pub use built::Built;
pub use fake::{Fake, Log};
pub use project::Project;
pub use store::{persist, store_edges, store_run, store_run_with_refs};
pub use workspace::{crate_dir, workspace};

use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

/// A node written by hand, with the fields the resolver reads set and the rest empty.
pub fn hand_node(
    kind: NodeKind,
    name: &str,
    qualified: &str,
    file: &str,
    language: Language,
    line: u32,
) -> Node {
    Node {
        id: format!("{}:{file}:{name}:{line}", kind.as_str()),
        kind,
        name: name.into(),
        qualified_name: qualified.into(),
        file_path: file.into(),
        language,
        start_line: line,
        end_line: line + 2,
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

/// A reference a test makes directly, of `kind`, from the node `from`, at `file:line`.
pub fn reference(
    from: &str,
    name: &str,
    kind: ReferenceKind,
    language: Language,
    file: &str,
    line: u32,
) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: kind,
        line,
        column: 0,
        file_path: file.into(),
        language,
        candidates: None,
        row_id: None,
        name_tail: None,
    }
}
