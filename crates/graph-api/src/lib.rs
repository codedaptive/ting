//! The read and write contracts for a single graph and a stack of graphs.
mod bounds;
mod files;
mod graph;
mod index;
mod layers;
mod row_ids;
mod sync;
mod top_level_signature_nodes;

use graph_data::health::{is_fallback_only, is_no_extractor, is_size_exceeded, tally_by_extension};
pub use graph_data::{
    BatchReport, CatalogNode, DominantFileResult, EdgeKey, GraphCounts, GraphError, IndexCompletion, LayerId,
    LayerState, NameSubstringMatch, NameSubstringOptions, ReferenceKey, ReplaceReport, SearchTotals, StoreBatch,
    SynthesisReplaceReport,
};
pub use row_ids::LayerDepth;
use shared_model::{
    missing_symbols, Edge, EdgeKind, FileRecord, Language, Node, NodeKind, ReferenceKind, UnresolvedReference,
};
use std::collections::{BTreeMap, BTreeSet};

// The same declarations drive the SQLite compatibility surface during migration.
macro_rules! declare {
    ($($item:item)*) => { $($item)* };
}
graph_files!(declare);
graph_graph!(declare);
graph_index!(declare);
graph_layers!(declare);
graph_row_ids!(declare);
graph_sync!(declare);
graph_top_level_signature_nodes!(declare);
graph_bounds!(LayeredRowIds);

/// Row access used inside a layer before it converts errors at the graph boundary.
pub mod backend {
    use shared_model::{Edge, UnresolvedReference};

    macro_rules! native_rows {
        ($(#[$doc:meta])* pub trait $name:ident { $($methods:tt)* }) => {
            $(#[$doc])* pub trait $name<GraphError> { $($methods)* }
        };
    }
    crate::graph_row_ids!(native_rows);
}

/// Shared checks for graph implementations. Enable only in dev-dependencies.
#[cfg(feature = "contracts")]
#[path = "../tests/contract/mod.rs"]
pub mod contract;
