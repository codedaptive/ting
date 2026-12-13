//! One function's inline facts (SPEC rule 64): the reasons 1 to 4 and 6 that apply, and its body and parameters when
//! reason 6 does not.

mod body_statements;
mod captures_applies;
mod defer_applies;
mod find_function;
mod function_bindings;
mod function_position;
mod inline_body;
mod inline_facts;
mod inline_facts_answer;
mod inline_param;
mod inline_params;
mod inline_reason;
mod last_segment;
mod multi_return_applies;
mod node_text;
mod own_nodes;
mod spawn_applies;
mod statement_text;
pub use function_position::FunctionPosition;
pub use inline_body::InlineBody;
pub use inline_facts::inline_facts;
pub use inline_facts_answer::InlineFactsAnswer;
pub use inline_param::InlineParam;
pub use inline_reason::InlineReason;
