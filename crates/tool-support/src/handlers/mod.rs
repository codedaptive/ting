//! Shared tool handler helpers: read-only annotations, the `projectPath` property, error answers, the open-failure
//! guidance, the refusal of a `format` that is not `text` or `json` (`format_refusal`), and argument readers,
//! alongside focus, node, symbol and Xiu answer helpers. A tool's read in one state of the index
//! (`answer_in_one_state`, or `read_caught_up`, which first catches a stale used file up once when a sync is lent)
//! gives a `OneStateAnswer`, which `one_state_text` ends with its completeness line (when it has one),
//! a `Stale:` line for each used file that differs on disk, and the `Index:` lines of the state it was read from;
//! `one_state_text_with_folder` ends it the same way with a `Folder:` line, the folder's own revision when it has
//! moved from the one the index records, between the `Stale:` and `Index:` lines. A
//! JSON answer read the same way (`answer_json_in_one_state`, or `answer_json_in_one_state_caught_up`) gets those as
//! the `completeness`, `indexState` and `staleFiles` keys of its object (`one_state_json`);
//! `one_state_json_with_folder` adds `folderRevision` after `indexState` when the revision moved.
//! `answer_json_in_one_state_caught_up` reads through `read_caught_up`, as does node's answer without source. A
//! symbol or node answer that shows source (SPEC-codegraph-server rule 55) reads through
//! `read_one_state_moved`, which also gives the folder's revision move (`folder_move`, none while the index is copied
//! in; explore asks it too), its guidance and unsettled reads included, and adds the used files that differ since the
//! recorded revision to the stale ones (`stale_with_moved`):
//! `answer_json_in_one_state_with_folder` reads it once (symbol), `read_moved_caught_up` catches up once first when
//! the read is stale or moved (node with source). An answer SPEC-codegraph-server rule 45 names reads through
//! `answer_judged_in_one_state` or `answer_json_judged_in_one_state` (or `answer_json_in_one_state_caught_up`); search,
//! callers and callees read through `tokens_saved::answer_noting_in_one_state`, which takes the judged flag. Over
//! an overlay layer not caught up over its base's new revision, every one of these answers the catch-up guidance
//! (`stale_layer_answer`, through `stale_layer_read`, which explore and orphans share), with its `not-run`
//! completeness for the judged answers. `crate::registry` adapts handlers
//! to the server's `Tool`.

pub mod focus;
pub mod node;
pub mod symbols;
pub mod xiu;
pub mod answer_in_one_state;
pub mod answer_json_in_one_state;
pub mod answer_json_in_one_state_caught_up;
pub mod answer_json_in_one_state_marked;
pub mod answer_json_in_one_state_with_folder;
pub mod answer_json_in_one_state_with_folder_marked;
pub mod answer_judged_in_one_state;
pub mod answer_json_judged_in_one_state;
pub mod clamped_number;
pub mod error_result;
pub mod folder_move;
pub mod format_refusal;
pub mod js_number;
mod marked_answer;
pub mod one_state_answer;
pub mod one_state_json;
pub mod one_state_json_with_folder;
pub mod one_state_text;
pub mod one_state_text_with_folder;
pub mod open_failure_guidance;
pub mod project_path_property;
pub mod read_caught_up;
pub mod read_moved_caught_up;
mod read_one_state;
mod read_one_state_marked;
mod read_one_state_moved;
mod read_one_state_moved_marked;
pub mod read_only_annotations;
pub mod required_string;
pub mod stale_layer_answer;
pub mod stale_layer_read;
pub mod stale_with_moved;
pub mod tool_failure;
pub use answer_in_one_state::answer_in_one_state;
pub use answer_json_in_one_state::answer_json_in_one_state;
pub use answer_json_in_one_state_caught_up::answer_json_in_one_state_caught_up;
pub use answer_json_in_one_state_marked::answer_json_in_one_state_marked;
pub use answer_json_in_one_state_with_folder::answer_json_in_one_state_with_folder;
pub use answer_json_in_one_state_with_folder_marked::answer_json_in_one_state_with_folder_marked;
pub use answer_judged_in_one_state::answer_judged_in_one_state;
pub use answer_json_judged_in_one_state::answer_json_judged_in_one_state;
pub use clamped_number::clamped_number;
pub use error_result::error_result;
pub use folder_move::folder_move;
pub use format_refusal::format_refusal;
pub use js_number::js_number;
pub use one_state_answer::OneStateAnswer;
pub use one_state_json::one_state_json;
pub use one_state_json_with_folder::one_state_json_with_folder;
pub use one_state_text::one_state_text;
pub use one_state_text_with_folder::one_state_text_with_folder;
pub use open_failure_guidance::OPEN_FAILURE_GUIDANCE;
pub use project_path_property::project_path_property;
pub use read_caught_up::read_caught_up;
pub use read_moved_caught_up::read_moved_caught_up;
pub(crate) use read_one_state::read_one_state;
pub use read_only_annotations::read_only_annotations;
pub use required_string::required_string;
pub use stale_layer_answer::stale_layer_answer;
pub use stale_layer_read::stale_layer_read;
pub use stale_with_moved::stale_with_moved;
pub use tool_failure::tool_failure;
#[cfg(any(test, feature = "test-support"))]
pub mod test_graph;
#[cfg(test)]
mod clamped_number_tests;
#[cfg(test)]
mod error_result_tests;
#[cfg(test)]
mod format_refusal_tests;
#[cfg(test)]
mod js_number_tests;
#[cfg(test)]
mod one_state_json_tests;
#[cfg(test)]
mod one_state_json_with_folder_tests;
#[cfg(test)]
mod one_state_text_tests;
#[cfg(test)]
mod one_state_text_with_folder_tests;
#[cfg(test)]
mod project_path_property_tests;
#[cfg(test)]
mod read_only_annotations_tests;
#[cfg(test)]
mod read_caught_up_tests;
#[cfg(test)]
mod required_string_tests;
#[cfg(test)]
mod stale_layer_answer_tests;
#[cfg(test)]
mod tool_failure_tests;
