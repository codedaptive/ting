//! `impact`: what changing a symbol reaches, read in one state of the index (`handle_impact`). Both forms
//! read the definitions and their radii through `look_up_impact` (an `ImpactLookup`): as the fork's `handleImpact`
//! prints it (`impact_parts`), or with `format` `json` (`read_impact_args`) as the CLI's impact JSON object
//! (`impact_json`, answered by `impact_json_answer`) with its completeness and index state.

mod format_focused_impact;
pub mod handle_impact;
mod impact_completeness;
pub mod impact_definition;
mod impact_json;
mod impact_json_answer;
mod impact_lookup;
mod impact_parts;
mod look_up_impact;
mod uncertain_entries;
pub(crate) use format_focused_impact::format_focused_impact;
pub use handle_impact::handle_impact;
pub use impact_completeness::impact_completeness;
pub use impact_definition::impact_definition;
pub(crate) use impact_json::impact_json;
pub(crate) use uncertain_entries::uncertain_entries;
