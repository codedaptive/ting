//! Values passed between callers, database operations and layers.

mod batch;
mod reports;
mod results;

pub use batch::{ImportInto, ResolutionEdge};
pub use graph_data::{
    BatchReport, DominantFileResult, EdgeKey, GraphCounts, IndexCompletion, NameSubstringMatch, NameSubstringOptions,
    ReferenceKey, ReplaceReport, SearchTotals, StoreBatch, SynthesisReplaceReport,
};
pub use reports::ResolveBatchReport;
pub use results::{StateRead, STATE_READ_TRIES};

/// A layer stamp uses the same identity as native store errors.
pub type LayerState = graph_data::LayerState<store_kit::LayerId>;
