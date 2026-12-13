//! The tools' open project: `IndexedProject`, the `ProjectHandle` the server's open-project table holds for an
//! indexed project, its openers (`open_indexed_project` for a plain index, `open_indexed_project_over` for a root over
//! its base stack), the seam from a handle back to it (`with_indexed_project`) and the stat of its index files
//! (`IndexStat`, `stat_index`). `IndexedProject` is also the symbol lookup's host (`SymbolLookupHost`): exact names
//! from the store, the node search on the store and its search sidecar.
//! `IndexedProject::open_overlay` opens an overlay over its base stack, top first, down to a full index: reads through
//! the graph's store answer the merged view, except the unlinked-references full-name read, which answers the overlay
//! file alone. Status answers with merged counts, the bottom index's sidecar flag, the overlay file's size and no
//! pending-changes figure. Search reads the bottom index's sidecar with the ids of the nodes the layers hold over it
//! (`layer_ids`) offered beside its hits. Both opens word a refusal with `database_open_error`.
//! Each opener has an `_in` form (`IndexedProject::open_in`, `IndexedProject::open_overlay_in`,
//! `open_indexed_project_in`, `open_indexed_project_over_in`) that opens the index, every layer's for an overlay, in
//! the data folder a request names (spec rule 39); the root-only forms read the server process's
//! data-folder variable (`CCTING_DIR`).
//! `IndexedProject::search_nodes`, `IndexedProject::search_nodes_js_limit` and
//! `IndexedProject::search_nodes_js_limit_raw_kind` share `search_nodes_limited`, which reads the current
//! `deprioritize` patterns per call to damp ranking without excluding matching paths.
//! `IndexedProject::has_base` says whether it is an overlay over a base.
//! `IndexedProject::read_state` runs a read of the project wholly within one state of its index (a `StateRead`).
//! `IndexedProject::stale_layer_states` gives the layer that is behind and an overlay stack's layer states when a
//! layer's pin no longer matches the layer below, so a tool answers the catch-up guidance in place of entries.
//! `IndexedProject::segment_matches` returns the segment vocabulary's names for prompt words, each verified against
//! the store as a `SegmentMatch` with its representative definition; explore's segment seeds are their names.

mod catalog;
mod context;
mod database_open_error;
mod handle;
mod indexed_project;
mod indexed_project_deprioritized_paths;
mod indexed_project_explore_miss_diagnostics;
mod open;
pub mod open_indexed_project;
pub mod open_indexed_project_in;
pub mod open_indexed_project_over;
pub mod open_indexed_project_over_in;
mod overlay;
mod query;
mod read;
pub mod stat_index;
#[cfg(feature = "test-support")]
pub mod test_project;
pub mod with_indexed_project;
mod words;

pub use indexed_project::IndexedProject;
pub use open_indexed_project::open_indexed_project;
pub use open_indexed_project_in::open_indexed_project_in;
pub use open_indexed_project_over::open_indexed_project_over;
pub use open_indexed_project_over_in::open_indexed_project_over_in;
pub use stat_index::stat_index;
pub use stat_index::IndexStat;
pub use tool_support_segments::SegmentMatch;
pub use with_indexed_project::with_indexed_project;
