//! Whether an answer is complete (SPEC-ting-server rules 45-47): the reasons an answer may be missing edges
//! (`ReasonKind`, `CompletenessReason`), their plain words (`reason_details`), the judgement an answer collects
//! (`Completeness`), its text line (`completeness_line`) and JSON object (`completeness_json`), and the reads the
//! reasons share (`dispatch_reachable`, and `unheld_paths`, `stored_not_indexed_counts` and `size_exceeded_not_indexed_count`, the files and paths not
//! in the index split into source files (`is_counted_source`), which the `not-indexed` reason counts, and data files and ignored paths,
//! the informational `dataFiles` count: `NotIndexedCounts`), the
//! judgement of an answer over a set of nodes that the callers and impact answers share (`nodes_completeness`), the
//! callers answer's judgement, called today by the MCP callers answer only (`callers_completeness`), and the judgement the callers
//! and impact answers share for a symbol not found (`not_found_completeness`). The state an answer was read from
//! (SPEC-codegraph-server rules 53, 54 and 56): its `Index:` lines (`index_state_line`; the `Folder:` line beside
//! them is `one_state_text_with_folder`, in `crate::handlers`) and `indexState` array (`index_state_json`), the folder
//! a layer's index belongs to (`layer_folder`), the
//! `incomplete-index` and `stale` reasons it gives (`Completeness::add_state`), the completeness an answer with none
//! of its own gives from an incomplete index (`state_completeness`), the
//! judgement of an answer whose every read saw the index change (`unsettled_completeness`, and
//! `unsettled_state_completeness`, which adds the `incomplete-index` reason) and that answer as text
//! (`unsettled_text`) and JSON (`unsettled_json`), and the used files' records (`used_records`), which of them differ
//! on disk (`stale_files`), the `Stale:` lines that list those in full (`stale_file_lines`), and those lines as a
//! block with a closing newline (`stale_block`).

pub mod callers_completeness;
pub mod completeness;
mod completeness_add;
mod completeness_add_state;
mod completeness_add_state_counted;
mod completeness_is_complete;
pub mod completeness_json;
pub mod completeness_line;
pub mod completeness_reason;
pub mod dispatch_reachable;
pub mod incomplete_index_reason;
pub mod index_state_json;
pub mod index_state_line;
mod is_counted_source;
mod layer_folder;
pub mod nodes_completeness;
pub mod not_found_completeness;
pub mod not_indexed_counts;
mod not_indexed_counts_add;
pub mod reason_details;
pub mod reason_kind;
pub mod size_exceeded_not_indexed_count;
pub mod stale_block;
pub mod stale_file_lines;
pub mod stale_files;
pub mod state_completeness;
pub mod state_completeness_counted;
pub mod stored_not_indexed_counts;
pub mod unsettled_completeness;
pub mod unsettled_json;
pub mod unsettled_json_counted;
pub mod unsettled_state_completeness;
pub mod unsettled_state_completeness_counted;
pub mod unsettled_text;
pub mod unsettled_text_counted;
pub mod unheld_paths;
pub mod used_records;
pub use callers_completeness::callers_completeness;
pub use completeness::Completeness;
pub use completeness_json::completeness_json;
pub use completeness_line::completeness_line;
pub use completeness_reason::CompletenessReason;
pub use dispatch_reachable::dispatch_reachable;
pub use incomplete_index_reason::incomplete_index_reason;
pub use index_state_json::index_state_json;
pub use index_state_line::index_state_line;
pub(crate) use is_counted_source::is_counted_source;
pub(crate) use layer_folder::layer_folder;
pub use nodes_completeness::nodes_completeness;
pub use not_found_completeness::not_found_completeness;
pub use not_indexed_counts::NotIndexedCounts;
pub use reason_details::reason_details;
pub use reason_kind::ReasonKind;
pub use size_exceeded_not_indexed_count::size_exceeded_not_indexed_count;
pub use stale_block::stale_block;
pub use stale_file_lines::stale_file_lines;
pub use stale_files::stale_files;
pub use state_completeness::state_completeness;
pub use state_completeness_counted::state_completeness_counted;
pub use stored_not_indexed_counts::stored_not_indexed_counts;
pub use unsettled_completeness::unsettled_completeness;
pub use unsettled_json::unsettled_json;
pub use unsettled_json_counted::unsettled_json_counted;
pub use unsettled_state_completeness::unsettled_state_completeness;
pub use unsettled_state_completeness_counted::unsettled_state_completeness_counted;
pub use unsettled_text::unsettled_text;
pub use unsettled_text_counted::unsettled_text_counted;
pub use unheld_paths::unheld_paths;
pub use used_records::used_records;
#[cfg(test)]
mod completeness_add_tests;
#[cfg(test)]
mod completeness_add_state_tests;
#[cfg(test)]
mod completeness_add_state_counted_tests;
#[cfg(test)]
mod completeness_is_complete_tests;
#[cfg(test)]
mod completeness_json_tests;
#[cfg(test)]
mod completeness_line_tests;
#[cfg(test)]
mod dispatch_reachable_tests;
#[cfg(test)]
mod incomplete_index_reason_tests;
#[cfg(test)]
mod index_state_json_tests;
#[cfg(test)]
mod index_state_line_tests;
#[cfg(test)]
mod is_counted_source_tests;
#[cfg(test)]
mod layer_folder_tests;
#[cfg(test)]
mod not_indexed_counts_add_tests;
#[cfg(test)]
mod reason_details_tests;
#[cfg(test)]
mod reason_kind_tests;
#[cfg(test)]
mod size_exceeded_not_indexed_count_tests;
#[cfg(test)]
mod stale_block_tests;
#[cfg(test)]
mod stale_file_lines_tests;
#[cfg(test)]
mod state_completeness_tests;
#[cfg(test)]
mod state_completeness_counted_tests;
#[cfg(test)]
mod stored_not_indexed_counts_tests;
#[cfg(test)]
mod unsettled_completeness_tests;
#[cfg(test)]
mod unsettled_json_tests;
#[cfg(test)]
mod unsettled_json_counted_tests;
#[cfg(test)]
mod unsettled_state_completeness_tests;
#[cfg(test)]
mod unsettled_state_completeness_counted_tests;
#[cfg(test)]
mod unsettled_text_tests;
#[cfg(test)]
mod unsettled_text_counted_tests;
