//! Reopen references affected by definition or module changes and resolve them again.

mod definition_delta;
mod definition_pairs;
mod delta_opens_synthesis;
mod distinct_files;
mod module_config_step;
mod plan_rebind;
mod rebind_reopen;
mod rebind_step;
mod rebind_wanted;
mod refresh_step;
mod resurrect_stale_resolution_edges;
mod summed_resolution;
mod sweep_step;

pub use definition_delta::definition_delta;
pub use definition_pairs::definition_pairs;
pub use delta_opens_synthesis::delta_opens_synthesis;
pub use module_config_step::module_config_step;
pub use rebind_step::rebind_step;
pub use refresh_step::refresh_step;
pub use sweep_step::sweep_step;

use graph_data::GraphError;
use shared_model::{Language, UnresolvedReference};
use store_types::ResolutionEdge;

/// Row-id operations for reopening references. All three must use the graph being synced.
pub struct RebindEdges<'a> {
    /// Read edges from a language affected by changed module settings.
    pub by_language: &'a dyn Fn(Language) -> Result<Vec<ResolutionEdge>, GraphError>,
    /// Read edges by target name under the fan-out limit and optional row watermark.
    pub by_name: &'a dyn Fn(&[&str], usize, Option<i64>) -> Result<Vec<ResolutionEdge>, GraphError>,
    /// Replace the selected edges and insert their pending references atomically.
    pub replace: &'a dyn Fn(&[i64], &[UnresolvedReference]) -> Result<usize, GraphError>,
}
