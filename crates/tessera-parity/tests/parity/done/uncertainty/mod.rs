//! Done 14 (SPEC-ting-server rules 49 to 51): `explore`, `impact` and `affected` mark each
//! low-confidence or name-only edge where it appears, the marked edges are the ones `suspects` lists, and the
//! confidence number is a ranking of how an edge was bound, never shown as a probability.
mod answer_kind;
mod answer_owner;
mod edge_line;
mod explore_edge_lines;
mod impact_uncertain_ids;
mod judge_affected_forms;
mod judge_affected_json;
mod judge_confidence_doc;
mod judge_explore_agreement;
mod judge_help_note;
mod judge_impact_agreement;
mod judge_impact_forms;
mod judge_impact_json;
mod judge_probability_words;
mod judge_text_marks;
mod kind_of_answer;
mod mark_form_failure;
mod probability_claim;
mod read_suspect_edges;
pub(crate) mod run_done_14;
mod suspect_edges;

pub use answer_kind::AnswerKind;
pub use answer_owner::answer_owner;
pub use edge_line::EdgeLine;
pub use explore_edge_lines::explore_edge_lines;
pub use impact_uncertain_ids::impact_uncertain_ids;
pub use judge_affected_forms::judge_affected_forms;
pub use judge_affected_json::judge_affected_json;
pub use judge_confidence_doc::judge_confidence_doc;
pub use judge_explore_agreement::judge_explore_agreement;
pub use judge_help_note::judge_help_note;
pub use judge_impact_agreement::judge_impact_agreement;
pub use judge_impact_forms::judge_impact_forms;
pub use judge_impact_json::judge_impact_json;
pub use judge_probability_words::judge_probability_words;
pub use judge_text_marks::judge_text_marks;
pub use kind_of_answer::kind_of_answer;
pub use mark_form_failure::mark_form_failure;
pub use probability_claim::probability_claim;
pub use read_suspect_edges::read_suspect_edges;
pub use suspect_edges::SuspectEdges;
