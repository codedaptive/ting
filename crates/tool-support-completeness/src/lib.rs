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
mod completeness_is_complete;
pub mod completeness_json;
pub mod completeness_line;
pub mod completeness_reason;
pub mod dispatch_reachable;
pub mod nodes_completeness;
pub mod not_found_completeness;
pub mod reason_details;
pub mod reason_kind;
pub mod unheld_paths;

pub use callers_completeness::callers_completeness;
pub use completeness::Completeness;
pub use completeness_json::completeness_json;
pub use completeness_line::completeness_line;
pub use completeness_reason::CompletenessReason;
pub use dispatch_reachable::dispatch_reachable;
pub use nodes_completeness::nodes_completeness;
pub use not_found_completeness::not_found_completeness;
pub use reason_details::reason_details;
pub use reason_kind::ReasonKind;
pub use unheld_paths::unheld_paths;
