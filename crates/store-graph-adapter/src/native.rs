//! Keep the store facade's original error and layer identity for its existing consumers.
//! Both surfaces use graph-api's declarations, so adding a method also checks the bridge.
use graph_data::health::{is_fallback_only, is_no_extractor, is_size_exceeded, tally_by_extension};
use graph_data::*;
use shared_model::{
    missing_symbols, Edge, EdgeKind, FileRecord, Language, Node, NodeKind, ReferenceKind, UnresolvedReference,
};
use std::collections::{BTreeMap, BTreeSet};
use store_kit::{LayerId, StoreError as GraphError};
use store_types::LayerState;

macro_rules! declare {
    ($($item:item)*) => { $($item)* };
}
graph_api::graph_files!(declare);
graph_api::graph_graph!(declare);
graph_api::graph_index!(declare);
graph_api::graph_layers!(declare);
graph_api::graph_sync!(declare);
graph_api::graph_top_level_signature_nodes!(declare);
use graph_api::LayerDepth;
graph_api::graph_bounds!(graph_api::backend::LayeredRowIds<GraphError>);
