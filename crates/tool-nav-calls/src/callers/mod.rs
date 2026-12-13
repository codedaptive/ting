//! `callers`: the callers of a symbol (`handle_callers`): as the fork's `handleCallers` prints them
//! (`symbols::neighbour_answer_noting`), or with `format` `json` as the CLI's callers JSON object (`callers_json`, over the
//! call-site rows `caller_rows` holds and `caller_rows_merge` merges) with its completeness and index state
//! (`callers_json_answer`). `CallersTool` serves it, a session call with its tokens-saved estimate
//! (`handle_callers_noting`).

mod caller_rows;
mod caller_rows_merge;
pub mod callers_definition;
mod callers_json;
mod callers_json_answer;
mod callers_tool;
mod callers_tool_call;
pub mod handle_callers;
mod handle_callers_noting;
pub use callers_definition::callers_definition;
pub use callers_tool::CallersTool;
pub use handle_callers::handle_callers;
