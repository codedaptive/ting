//! The read and write contracts for a single graph and a stack of graphs.
mod bounds;
mod files;
mod graph;
mod index;
mod layers;
mod row_ids;
mod status;
pub use status::*;
mod sync;
mod top_level_signature_nodes;

pub use bounds::*;
pub use files::*;
pub use graph::*;
use graph_data::health::{is_fallback_only, is_no_extractor, is_size_exceeded, tally_by_extension};
pub use graph_data::{
    BatchReport, CatalogNode, DominantFileResult, EdgeKey, GraphCounts, GraphError, IndexCompletion, LayerId,
    LayerState, NameSubstringMatch, NameSubstringOptions, ReferenceKey, ReplaceReport, SearchTotals, StoreBatch,
    SynthesisReplaceReport,
};
pub use index::*;
pub use layers::*;
pub use row_ids::*;
use shared_model::{
    missing_symbols, Edge, EdgeKind, FileRecord, Language, Node, NodeKind, ReferenceKind, UnresolvedReference,
};
use std::collections::{BTreeMap, BTreeSet};
pub use sync::*;
pub use top_level_signature_nodes::*;

/// Shared checks for graph implementations. Enable only in dev-dependencies.
#[cfg(feature = "contracts")]
#[path = "../tests/contract/mod.rs"]
pub mod contract;

/// Commit one resolution batch atomically. Delete and park by row id, even for identical reference keys.
pub type CommitResolution<'a> = dyn Fn(
    &[Edge],
    &[i64],
    &[UnresolvedReference],
) -> Result<store_types::ResolveBatchReport, GraphError> + 'a;
