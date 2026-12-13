//! Done 13 (SPEC-ting-server rules 45 to 48): every `callers`, `impact`, `orphans` and `affected` answer
//! says whether it is complete and names each reason it may be missing edges, an empty answer says what was searched
//! and never what exists, and `affected` says it measures graph reachability, not test coverage.
//! forms.tsv lists the answers bin/done-13.sh asks; run_done_13 judges them.
mod completeness_line_details;
mod completeness_owner;
mod completeness_stream;
mod done_answer;
mod judge_affected_basis;
mod judge_completeness;
mod judge_done_13;
mod judge_empty_answer;
mod judge_reasons;
mod judge_same_completeness;
mod read_done_answer;
mod reason_kind_of;
pub(crate) mod run_done_13;
mod stdout_json;

pub use completeness_line_details::completeness_line_details;
pub use completeness_owner::completeness_owner;
pub use completeness_stream::completeness_stream;
pub use done_answer::DoneAnswer;
pub use judge_affected_basis::judge_affected_basis;
pub use judge_completeness::judge_completeness;
pub use judge_done_13::judge_done_13;
pub use judge_empty_answer::judge_empty_answer;
pub use judge_reasons::judge_reasons;
pub use judge_same_completeness::judge_same_completeness;
pub use read_done_answer::read_done_answer;
pub use reason_kind_of::reason_kind_of;
pub use stdout_json::stdout_json;
