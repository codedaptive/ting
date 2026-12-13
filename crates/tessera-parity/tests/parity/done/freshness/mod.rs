//! Done 15 (SPEC-ting-server rules 52 to 56): every answer names the index state it came from, reads one
//! state, shows source and relationships from that same state, and never shows a cut-short build as finished. Its
//! four cases: an edit made while a query runs, a branch switch, an index copied in from a sibling worktree, and a
//! build cut short. bin/done-15.sh asks the answers (queries.sh and cases/*.sh) and runs run_done_15 on them.
mod answer_state;
mod case_files;
mod case_verdict;
mod edit_lines;
mod index_layer;
mod is_source_line;
mod json_state;
mod judge_branch_switch;
mod judge_copied_in;
mod judge_cut_short;
mod judge_edit_one_state;
mod judge_edit_while_query;
mod judge_query_answer;
mod named_state;
mod raw_answer;
mod read_case_files;
pub(crate) mod run_done_15;
mod same_revision;
mod split_raw;
mod state_owner;
mod step_state;
mod text_state;

pub use answer_state::answer_state;
pub use case_files::CaseFiles;
pub use case_verdict::case_verdict;
pub use edit_lines::edit_lines;
pub use index_layer::IndexLayer;
pub use is_source_line::is_source_line;
pub use json_state::json_state;
pub use judge_branch_switch::judge_branch_switch;
pub use judge_copied_in::judge_copied_in;
pub use judge_cut_short::judge_cut_short;
pub use judge_edit_one_state::judge_edit_one_state;
pub use judge_edit_while_query::judge_edit_while_query;
pub use judge_query_answer::judge_query_answer;
pub use named_state::NamedState;
pub use raw_answer::RawAnswer;
pub use read_case_files::read_case_files;
pub use same_revision::same_revision;
pub use split_raw::split_raw;
pub use state_owner::state_owner;
pub use step_state::step_state;
pub use text_state::text_state;
