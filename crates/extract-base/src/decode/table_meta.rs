//! `TableMeta`: what the meta table says about one file's tables.

use ::shared_model::ExtractionError;

/// The row counts of the three row tables and the errors the walker reported.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TableMeta {
    pub node_count: usize,
    pub edge_count: usize,
    pub ref_count: usize,
    pub errors: Vec<ExtractionError>,
}
