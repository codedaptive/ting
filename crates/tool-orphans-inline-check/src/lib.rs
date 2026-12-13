//! The tool of Xiu's C3 `inline_check` (server spec rule 64): its definition, the verdict over its reasons,
//! its answer read from one state of the index (the found symbol's inline facts, its call sites with their argument
//! side effects, and the contract words of extract's reasons), and the tool that serves it.

mod answer_inline_check;
mod call_sites;
mod facts_answer;
mod handle_inline_check;
mod inline_check_definition;
mod inline_check_tool;
mod inline_check_tool_call;
mod read_inline_check;
pub use answer_inline_check::answer_inline_check;
pub use handle_inline_check::handle_inline_check;
pub use inline_check_definition::inline_check_definition;
pub use inline_check_tool::InlineCheckTool;
pub use tool_orphans_verdict::inline_verdict;
