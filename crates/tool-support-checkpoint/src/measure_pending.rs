//! Measure only a complete index.
use graph_data::IndexCompletion;
use graph_api::IndexStatusReads;

/// An incomplete or unrecorded index and a failed read all give an unknown count.
/// Never start discovery before the completion check succeeds.
pub fn measure_pending(graph: &dyn IndexStatusReads, count: impl FnOnce() -> Option<usize>) -> Option<usize> {
    if graph.completion().ok()? != IndexCompletion::Complete {
        return None;
    }
    count()
}
