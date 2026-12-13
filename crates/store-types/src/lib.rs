//! Values passed between callers, database operations and layers.

mod results;
pub use results::{
    DominantFileResult, EdgeKey, GraphCounts, IndexCompletion, LayerState, NameSubstringMatch, NameSubstringOptions,
    StateRead, STATE_READ_TRIES,
};
mod batch;
pub use batch::{ImportInto, ReferenceKey, ResolutionEdge, SearchTotals, StoreBatch, SynthesisReplaceReport};
mod reports;
pub use reports::{BatchReport, ReplaceReport, ResolveBatchReport};
